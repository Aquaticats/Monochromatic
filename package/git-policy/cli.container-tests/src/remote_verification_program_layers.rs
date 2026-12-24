//! Production layers behind `SystemProgramOperations`.
//! Each gate program operation delegates to the existing Rust image,
//! profile,
//! Clippy and PID-control layer functions,
//! keeping the program word,
//! argument array and typed refusal of the deployed TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const operations = { pullTheBase, syscallProfile, ensureTheBase, buildTheTestImage, gateClippyToolchain, runThePidNamespaceControls, runCommand };
//! ```

/// What:
///  `RefCell`,
///  `BTreeMap`,
///  `Write` and path types hold injectable runners,
///  outputs and repository paths.
/// Why:
///  trait methods take `&self` while the shared layer runners mutate their recorded state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = { commands: [], warnings: '' };
/// ```
use std::cell::RefCell;
/// What:
///  `BTreeMap` is a sorted key-to-value map used here for one command's whole environment.
///  Its sibling `HashMap` would give the pairs no stable order.
/// Why:
///  the environment passed to `rustup which` is held in one value the struct can keep beside other settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment: Record<string, string> = {};
/// ```
use std::collections::BTreeMap;
/// What:
///  `Write` is the trait that gives an output sink its byte-writing methods.
///  Its sibling `std::fmt::Write` writes text only and would not take the pull warnings' raw bytes.
/// Why:
///  the struct stores its warning destination as `Box<dyn Write>`,
///  either standard error or a test buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` an owned growable one.
///  Their sibling `String` would lose the platform's path rules.
/// Why:
///  borrowed paths reach the layer functions while the owned copy lives in the struct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = resolve(import.meta.dirname, '../../../..');
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `GateCommandRunner`,
///  `PlainGateCommands`,
///  `PidControlRunner` and the PID control entry run the gate's external image,
///  profile and control commands.
/// Why:
///  the production adapter routes every command through the repository's shared bounded runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runThePidNamespaceControls } from './native-rented-gate-pid-namespace-controls.ts';
/// ```
use crate::remote_prepare_gate_command::{
    GateCommandRunner,
    PlainGateCommands,
};
/// What:
///  `PidControlRunner` is the runner the PID-control layer takes,
///  `default_crate_directory` names the package folder,
///  and `run_the_pid_namespace_controls_with` runs the four controls.
///  Their sibling a second control runner here would duplicate the layer the production program already uses.
/// Why:
///  the gate program's PID stage needs the four controls run with an injectable runner that a test can replace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runThePidNamespaceControls } from './native-rented-gate-pid-namespace-controls.ts';
/// ```
use crate::remote_prepare_pid_controls::{
    PidControlRunner,
    default_crate_directory,
    run_the_pid_namespace_controls_with,
};

/// What:
///  `PlainPodmanSecurity`,
///  `PodmanSecurityReporter` and `syscall_profile_for_the_gate_containers`
///  read podman's security report and derive the container seccomp profile.
/// Why:
///  the gate program's syscall profile step uses the existing profile layer without a second parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { syscallProfileForTheGateContainers } from './native-gate-syscall-profile.ts';
/// ```
use crate::gate_profile_podman_report::{
    PlainPodmanSecurity,
    PodmanSecurityReporter,
};
/// What:
///  `syscall_profile_for_the_gate_containers` derives the containers' seccomp profile and its arguments from podman's own report.
///  Its sibling writing the profile JSON here would repeat what the profile layer already does.
/// Why:
///  the gate program's profile step calls the existing layer rather than a second copy of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { syscallProfileForTheGateContainers } from './native-gate-syscall-profile.ts';
/// ```
use crate::gate_profile_syscall_profile::syscall_profile_for_the_gate_containers;

/// What:
///  `pull_the_base_with` and `local_image_ids` resolve and pull the CachyOS base.
/// Why:
///  the gate program's first image step calls the existing pull layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pullTheBase } from './native-rented-gate-images.ts';
/// ```
use crate::remote_prepare_gate_images_pull::{
    PulledCachyos,
    local_image_ids,
    pull_the_base_with,
};

/// What:
///  `ensure_the_base_with` builds or reuses the derived base image.
/// Why:
///  the program's base step calls the existing derived-base layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureTheBase } from './native-rented-gate-images.ts';
/// ```
use crate::remote_prepare_gate_images_derived::ensure_the_base_with;

/// What:
///  `build_the_test_image_with` writes the context and builds the test image.
/// Why:
///  the program's compile stage calls the existing image layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildTheTestImage } from './native-rented-gate-images.ts';
/// ```
use crate::remote_prepare_gate_images::{
    BuiltImage as LayerBuiltImage,
    build_the_test_image_with,
};

/// What:
///  `ClippyToolchain` and `gate_clippy_toolchain` read the locked toolchain and its sysroot.
/// Why:
///  the Clippy container step mounts the same locked toolchain the existing layer reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateClippyToolchain } from './native-gate-clippy-toolchain.ts';
/// ```
use crate::gate_arguments_clippy_toolchain::{
    ClippyToolchain as LayerClippyToolchain,
    gate_clippy_toolchain as read_clippy_toolchain,
};

/// What:
///  `repository_root` and `running_as_root` supply the production paths and account choice.
/// Why:
///  the gate program reads repository files from the checkout and hands PID controls to the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = resolve(import.meta.dirname, '../../../..');
/// const runAsRoot = process.getuid?.() === 0;
/// ```
use crate::container_image_base_image_constants::repository_root;
/// What:
///  `running_as_root` reports whether this process's real user number is zero.
///  Its sibling checking the effective user would not match the account decision the machine's script makes.
/// Why:
///  the production layers decide from it whether the PID controls are handed to the machine's account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runningAsRoot = process.getuid?.() === 0;
/// ```
use crate::remote_prepare_pid_control_words::running_as_root;

/// What:
///  `run_verification_program_command` is the Node-compatible command runner.
/// Why:
///  program requests share one capture,
///  allow-failure and deadline implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
use crate::remote_verification_program_command::{
    KeptProgramOutput,
    ProcessProgramOutput,
    ProgramCommandOutcome,
    run_verification_program_command_with,
};

/// Import the stage records the controls and the containers answer with.
///
/// What:
///     `StageJob` is a stage that can run on another thread,
///     `StageEnd` how it ended,
///     and `answer_of` runs and measures one.
/// Why:
///     The controls and the containers run beside each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerOf, type StageJob, type StageEnd } from './remote-verdict-stages.ts';
/// ```
use crate::remote_verdict_stages::{
    StageEnd,
    StageJob,
    answer_of,
};
/// What:
///  `RemoteVerdictError` is the typed refusal returned to the gate lifecycle.
/// Why:
///  each existing layer error keeps its TypeScript class name where the refusal type permits it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(message);
/// ```
use crate::remote_verdict_error::RemoteVerdictError;

/// What:
///  The typed program records and trait are the adapter's public contract.
/// Why:
///  each method converts existing layer records into the same shapes the gate lifecycle uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PulledBase = { cachyosImage: string };
/// ```
use crate::remote_verdict_program_operations::{
    BuiltImage,
    ClippyToolchain,
    ProgramCommandRequest,
    PulledBase,
    SyscallProfile,
};

/// What:
///  `ProgramLayerParts` holds every injectable runner and path of the production layers.
/// Why:
///  tests replay captured cases with native stand-ins while production supplies the real defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramLayerParts = { commands, pidRunner, security, securityEnvironment, repositoryRoot, crateDirectory, runAsRoot, rustupEnvironment, lines, warnings };
/// ```
pub struct ProgramLayerParts {
    /// Runner for resolver,
    /// Podman and Cargo commands of the image steps.
    pub commands: Box<dyn GateCommandRunner>,
    /// Runner for the four PID-namespace control calls.
    /// `Send`,
    /// because the controls run on a thread of their own.
    pub pid_runner: Box<dyn PidControlRunner + Send>,
    /// Reporter reading podman's security settings.
    pub security: Box<dyn PodmanSecurityReporter>,
    /// Optional complete environment for the podman security query.
    pub security_environment: Option<Vec<(String, String)>>,
    /// Repository root holding the base Containerfile,
    /// lock and wrapper crates.
    pub repository_root: PathBuf,
    /// Crate folder inside the unpacked tree for the PID controls.
    pub crate_directory: String,
    /// Whether the current process runs as root.
    pub run_as_root: bool,
    /// Optional complete environment handed to `rustup which`.
    pub rustup_environment: Option<BTreeMap<String, String>>,
    /// Optional complete environment for the gate program's host commands.
    pub command_environment: Option<Vec<(String, String)>>,
    /// Destination for the stage lines the layer functions print.
    pub lines: Box<dyn FnMut(&str)>,
    /// Destination for pull warnings.
    pub warnings: Box<dyn Write>,
}

/// What:
///  `RemoteVerificationProgramLayers` is the stateful adapter behind `SystemProgramOperations`.
/// Why:
///  it keeps the last pulled base and lends its runners to the existing layer functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layers = { parts, pulled: undefined };
/// ```
pub struct RemoteVerificationProgramLayers {
    /// The runner every resolver,
    /// Podman and Cargo command of the image steps goes through,
    /// held behind `RefCell` because trait methods take `&self` and a runner records its calls.
    commands: RefCell<Box<dyn GateCommandRunner>>,
    /// The runner the four PID-namespace control calls go through,
    /// separate from `commands` so a test can observe them apart from the image steps.
    pid_runner: RefCell<Option<Box<dyn PidControlRunner + Send>>>,
    /// Reads podman's security settings when the gate containers' seccomp profile is derived.
    security: Box<dyn PodmanSecurityReporter>,
    /// Complete environment for the podman security query,
    /// or none to inherit this process's environment.
    security_environment: Option<Vec<(String, String)>>,
    /// The checkout's top folder,
    /// from which the base Containerfile,
    /// the lock and the wrapper crates are read.
    repository_root: PathBuf,
    /// The test package's folder inside the unpacked tree on the machine,
    /// where the PID-namespace controls are started.
    crate_directory: String,
    /// Whether this process runs as root,
    /// which decides whether the PID controls are handed to the machine's account.
    run_as_root: bool,
    /// Complete environment handed to `rustup which`,
    /// or none to inherit this process's environment.
    rustup_environment: Option<BTreeMap<String, String>>,
    /// Complete environment handed to the gate program's host commands,
    /// or none to inherit this process's environment.
    command_environment: Option<Vec<(String, String)>>,
    /// Receives each stage line the existing layer functions print,
    /// standard output in production and a recorder in a test.
    lines: RefCell<Box<dyn FnMut(&str)>>,
    /// Receives pull warnings,
    /// standard error in production and a buffer in a test.
    warnings: RefCell<Box<dyn Write>>,
    /// The last base pull's record,
    /// kept so the base step reuses its content-addressed id instead of pulling again.
    pulled: RefCell<Option<PulledCachyos>>,
}

/// What:
///  `impl RemoteVerificationProgramLayers` holds the adapter's runtime methods.
///  Its sibling free functions would lose the last pulled base the struct keeps.
/// Why:
///  the gate lifecycle asks one `SystemProgramOperations` object for every stage,
///  so each stage is a method here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RemoteVerificationProgramLayers { ... }
/// ```
impl RemoteVerificationProgramLayers {
    /// Build the production layers from the repository paths and the shared runners.
    pub fn production() -> Self {
        let parts: ProgramLayerParts = ProgramLayerParts {
            commands: Box::new(PlainGateCommands::new()),
            pid_runner: Box::new(PlainGateCommands::new()),
            security: Box::new(PlainPodmanSecurity::new()),
            security_environment: None,
            repository_root: repository_root(),
            crate_directory: String::from(default_crate_directory()),
            run_as_root: running_as_root(),
            rustup_environment: None,
            command_environment: None,
            lines: Box::new(|line: &str| println!("{line}")),
            warnings: Box::new(std::io::stderr()),
        };
        return Self::from_parts(parts);
    }

    /// Build layers from explicit injectable parts.
    pub fn from_parts(parts: ProgramLayerParts) -> Self {
        return Self {
            commands: RefCell::new(parts.commands),
            pid_runner: RefCell::new(Some(parts.pid_runner)),
            security: parts.security,
            security_environment: parts.security_environment,
            repository_root: parts.repository_root,
            crate_directory: parts.crate_directory,
            run_as_root: parts.run_as_root,
            rustup_environment: parts.rustup_environment,
            command_environment: parts.command_environment,
            lines: RefCell::new(parts.lines),
            warnings: RefCell::new(parts.warnings),
            pulled: RefCell::new(None),
        };
    }

    /// Remember a pulled base whose content-addressed ID a later base step needs.
    pub fn remember_pulled(&self, pulled: PulledCachyos) {
        self.pulled.replace(Some(pulled));
    }

    /// Clone the last pulled base record,
    /// when a pull has run.
    pub fn pulled_record(&self) -> Option<PulledCachyos> {
        return self.pulled.borrow().clone();
    }

    /// Print one stage line to the configured line printer.
    fn print_line(&self, line: &str) {
        let mut printer = self.lines.borrow_mut();
        printer(line);
    }

    /// The four PID-namespace controls as a stage of their own,
    /// whose output is their verdict lines.
    /// The runner is moved into the stage,
    /// so a second call answers a stage that never began.
    pub fn pid_namespace_controls_job(&self) -> StageJob {
        // What: `take` moves the runner out and leaves `None` behind.
        // Why:  the stage owns it on its own thread.
        let taken: Option<Box<dyn PidControlRunner + Send>> = self.pid_runner.borrow_mut().take();
        // Owned copies, because the stage outlives this borrow of the layers.
        let crate_directory: String = self.crate_directory.clone();
        let run_as_root: bool = self.run_as_root;
        return Box::new(move || {
            return answer_of(move || {
                let Some(mut runner) = taken else {
                    return (
                        StageEnd::NeverBegan(String::from(
                            "these layers already handed their controls to a stage",
                        )),
                        Vec::new(),
                        Vec::new(),
                    );
                };
                let mut printed: Vec<u8> = Vec::new();
                let outcome = run_the_pid_namespace_controls_with(
                    crate_directory.as_str(),
                    run_as_root,
                    runner.as_mut(),
                    |line: &str| {
                        printed.extend_from_slice(line.as_bytes());
                        printed.push(b'\n');
                    },
                );
                return (StageEnd::Status(outcome.status), printed, Vec::new());
            });
        });
    }

    /// One container started by this request,
    /// as a stage that keeps everything the container wrote.
    pub fn container_job(
        &self,
        request: ProgramCommandRequest,
    ) -> StageJob {
        // An owned copy, because the stage outlives this borrow of the layers.
        let environment: Option<Vec<(String, String)>> = self.command_environment.clone();
        return Box::new(move || {
            return answer_of(move || {
                let mut output: KeptProgramOutput = KeptProgramOutput::default();
                let end: StageEnd = match run_verification_program_command_with(
                    &request,
                    environment.as_deref(),
                    &mut output,
                ) {
                    Ok(outcome) => StageEnd::Status(outcome.status.unwrap_or(-1)),
                    Err(error) => StageEnd::NoStatus(error.to_string()),
                };
                return (end, output.stdout, output.stderr);
            });
        });
    }

    /// Pull the CachyOS base and keep its full record for the derived base step.
    pub fn pull_the_base(&self) -> Result<PulledBase, RemoteVerdictError> {
        let root: PathBuf = self.repository_root.clone();
        let mut runner = self.commands.borrow_mut();
        let mut warnings = self.warnings.borrow_mut();
        let pulled: PulledCachyos =
            pull_the_base_with(runner.as_mut(), root.as_path(), warnings.as_mut())
                .map_err(|error| return RemoteVerdictError::verification(error.message()))?;
        let image: String = pulled.cachyos_image.clone();
        self.pulled.replace(Some(pulled));
        return Ok(PulledBase {
            cachyos_image: image,
        });
    }

    /// Derive the gate containers' seccomp profile and its arguments and lines.
    pub fn syscall_profile(
        &self,
        evidence_directory: &Path,
    ) -> Result<SyscallProfile, RemoteVerdictError> {
        let evidence: String = evidence_directory.to_string_lossy().into_owned();
        let environment: Option<&[(String, String)]> =
            self.security_environment.as_deref();
        let profile = syscall_profile_for_the_gate_containers(
            evidence.as_str(),
            self.security.as_ref(),
            environment,
        )
        .map_err(|error| {
            return match error.name() {
                "Error" => RemoteVerdictError::plain(error.to_string()),
                _ => RemoteVerdictError::verification(error.to_string()),
            };
        })?;
        return Ok(SyscallProfile {
            arguments: profile.arguments,
            lines: profile.lines,
        });
    }

    /// Ensure the derived base exists and answer its ID.
    pub fn ensure_the_base(
        &self,
        pulled: &PulledBase,
    ) -> Result<String, RemoteVerdictError> {
        let cached: Option<PulledCachyos> = self.pulled.borrow().clone();
        let source: PulledCachyos = match cached {
            Some(stored) if stored.cachyos_image == pulled.cachyos_image => stored,
            _ => {
                let mut lookup = self.commands.borrow_mut();
                let ids: Vec<String> =
                    local_image_ids(lookup.as_mut(), pulled.cachyos_image.as_str());
                let Some(found) = ids.first() else {
                    return Err(RemoteVerdictError::verification(format!(
                        "Pulling {} failed (status none) and the host holds no copy. ",
                        pulled.cachyos_image
                    )));
                };
                PulledCachyos {
                    cachyos_image: pulled.cachyos_image.clone(),
                    cachyos_image_id: found.clone(),
                }
            }
        };
        let root: PathBuf = self.repository_root.clone();
        let mut runner = self.commands.borrow_mut();
        let base: String = ensure_the_base_with(
            runner.as_mut(),
            &source,
            root.as_path(),
            |line: &str| self.print_line(line),
        )
        .map_err(|error| return RemoteVerdictError::verification(error.message()))?;
        return Ok(base);
    }

    /// Build the gate test image and map its result record.
    pub fn build_the_test_image(
        &self,
        base: &str,
        context: &Path,
        test_image: &str,
    ) -> Result<BuiltImage, RemoteVerdictError> {
        let root: PathBuf = self.repository_root.clone();
        let mut runner = self.commands.borrow_mut();
        let built: LayerBuiltImage = build_the_test_image_with(
            runner.as_mut(),
            root.as_path(),
            base,
            context,
            test_image,
            |line: &str| self.print_line(line),
        )
        .map_err(|error| return RemoteVerdictError::verification(error.message()))?;
        return Ok(match built {
            LayerBuiltImage::Built {
                image,
            } => BuiltImage::Built {
                image,
            },
            LayerBuiltImage::Failed => BuiltImage::Failed,
        });
    }

    /// Read the locked Clippy toolchain and its sysroot.
    pub fn gate_clippy_toolchain(
        &self,
        crate_directory: &Path,
    ) -> Result<ClippyToolchain, RemoteVerdictError> {
        let start: String = crate_directory.to_string_lossy().into_owned();
        let resolved: LayerClippyToolchain = read_clippy_toolchain(
            start.as_str(),
            self.rustup_environment.as_ref(),
        )
        .map_err(|error| {
            return match error.name() {
                "NativeVerificationError" => {
                    RemoteVerdictError::verification(error.message())
                }
                _ => RemoteVerdictError::plain(error.message()),
            };
        })?;
        return Ok(ClippyToolchain {
            toolchain: resolved.toolchain,
            sysroot: resolved.sysroot,
        });
    }

    /// Run one command directly and answer its status.
    pub fn run_command(
        &self,
        request: &ProgramCommandRequest,
    ) -> Result<i32, RemoteVerdictError> {
        let environment: Option<&[(String, String)]> =
            self.command_environment.as_deref();
        let mut output: ProcessProgramOutput = ProcessProgramOutput;
        let outcome = run_verification_program_command_with(request, environment, &mut output)?;
        return Ok(outcome.status.unwrap_or(-1));
    }

    /// Run one command directly and answer its status with what it printed.
    pub fn run_command_for_answer(
        &self,
        request: &ProgramCommandRequest,
    ) -> Result<ProgramCommandOutcome, RemoteVerdictError> {
        let environment: Option<&[(String, String)]> =
            self.command_environment.as_deref();
        let mut output: ProcessProgramOutput = ProcessProgramOutput;
        return run_verification_program_command_with(request, environment, &mut output);
    }
}
