//! The typed host seam and production host of the controls-only command.
//!
//! What:
//!  Exposes the top-level refusal type,
//!  the disposable context trait,
//!  the command host trait and its production implementation.
//! Why:
//!  Tests inject inert stand-ins while the command runs Podman and the shared supervisor in production.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-only.ts host calls
//! ```

/// Import the planted-evidence decision setting.
use crate::planted_evidence_ensure::PlantedControlSetting;
/// Import the planted-evidence refusal shape.
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the production planted guard host.
use crate::planted_guards_host::NativePlantedGuardHost;
/// Import the serial control table runner.
use crate::planted_guards_run_controls::run_planted_controls as run_control_table;
/// Import the shared captured command outcome and request.
use git_policy_cli_container_tests::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
    run_command,
};
/// Import the shared disposable context helper.
use git_policy_cli_container_tests::image_retention_scratch::{
    NativeContext,
    create_native_context,
};
/// Import the shared container-limit tooling error.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError as ContainerToolingError;
/// Import the shared mutation-argument tooling error.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError as MutationToolingError;
/// Import formatting for the top-level refusal.
use std::fmt;
/// Import stream writing.
use std::io::Write;
/// Import borrowed path types.
use std::path::Path;

/// A top-level refusal that TypeScript leaves uncaught.
///
/// What:
///  Preserves the tooling,
///  verification or filesystem error class and sentence.
/// Why:
///  The binary prints the first error line and exits one as Node does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Error = CargoMutantsToolingError | NativeVerificationError | Error;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlantedControlsCommandError {
    /// A container limit option was rejected.
    ContainerLimits(
        /// What:
        /// `ContainerToolingError` is the shared crate's typed refusal for container limit options;
        /// its sibling `MutationToolingError` holds image argument refusals instead.
        /// Why:
        /// a rejected memory or CPU limit keeps its own container refusal type.
        ContainerToolingError,
    ),
    /// An image option or leftover argument was rejected.
    MutationArguments(
        /// What:
        /// `MutationToolingError` is the shared crate's typed refusal for image options and leftover arguments;
        /// its sibling `ContainerToolingError` holds container limit refusals instead.
        /// Why:
        /// a rejected image option or leftover argument keeps its own mutation refusal type.
        MutationToolingError,
    ),
    /// An image inspection,
    /// filesystem or context refusal.
    Evidence(
        /// What:
        /// `PlantedEvidenceError` is this crate's typed refusal for evidence inspection,
        /// filesystem and context checks;
        /// its sibling the two tooling error types cover option parsing instead.
        /// Why:
        /// an evidence refusal keeps its own error class name and sentence.
        PlantedEvidenceError,
    ),
}

/// Helpers that read one top-level refusal as its JavaScript fields.
impl PlantedControlsCommandError {
    /// The stable JavaScript error class name.
    pub fn name(&self) -> &str {
        return match self {
            PlantedControlsCommandError::ContainerLimits(_error) => {
                "CargoMutantsToolingError"
            }
            PlantedControlsCommandError::MutationArguments(_error) => {
                "CargoMutantsToolingError"
            }
            PlantedControlsCommandError::Evidence(error) => error.name(),
        };
    }

    /// The refusal sentence without its class name.
    pub fn message(&self) -> String {
        return match self {
            PlantedControlsCommandError::ContainerLimits(error) => error.to_string(),
            PlantedControlsCommandError::MutationArguments(error) => {
                String::from(error.message())
            }
            PlantedControlsCommandError::Evidence(error) => {
                String::from(error.message())
            }
        };
    }

    /// The `Name: message` text Node prints for an uncaught error.
    pub fn js_string(&self) -> String {
        return format!("{}: {}", self.name(), self.message());
    }
}

/// Render one top-level refusal through its sentence.
impl fmt::Display for PlantedControlsCommandError {
    /// Write the error's `Name: message` text.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.js_string().as_str());
    }
}

/// Mark the top-level refusal as a standard error.
impl std::error::Error for PlantedControlsCommandError {}

/// One disposable context directory that removes itself on drop.
///
/// What:
///  Exposes the context path while its owner keeps the cleanup guard alive.
/// Why:
///  Production wraps the shared native context and tests wrap a disposable test directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DisposableTempDir = { readonly path: string; [Symbol.asyncDispose](): Promise<void> };
/// ```
pub trait PlantedControlsContext {
    /// Borrow the context directory path.
    fn path(&self) -> &Path;
}

/// Production context around the shared native scratch helper.
struct NativeCommandContext {
    /// Owning guard whose drop removes the context tree.
    native: NativeContext,
}

/// Expose the shared native context path.
impl PlantedControlsContext for NativeCommandContext {
    /// Borrow the native context path.
    fn path(&self) -> &Path {
        return self.native.path();
    }
}

/// External effects the command adapter reads or runs.
///
/// What:
///  Runs the image inspection Podman call,
///  creates the disposable context,
///  and runs the planted control table.
/// Why:
///  Tests inject inert stand-ins while production uses Podman and the shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Host {
///   runPodman(args: string[]): Promise<CommandOutcome>;
///   createNativeContext(input: { prefix: string }): Promise<DisposableTempDir>;
///   runPlantedControls(setting: PlantedControlSetting): Promise<void>;
/// }
/// ```
pub trait PlantedControlsCommandHost {
    /// Run one complete Podman argument array with captured output.
    fn run_podman(
        &mut self,
        args: &[String],
    ) -> Result<CommandOutcome, PlantedEvidenceError>;
    /// Create one uniquely named disposable context under the chosen base.
    fn create_context(
        &mut self,
        prefix: &str,
    ) -> Result<Box<dyn PlantedControlsContext>, PlantedEvidenceError>;
    /// Run the control table serially and write its evidence.
    fn run_planted_controls(
        &mut self,
        setting: &PlantedControlSetting,
        stdout: &mut dyn Write,
    ) -> Result<(), PlantedEvidenceError>;
}

/// Production host over the shared supervisor and native context helper.
///
/// What:
///  Runs Podman through the shared process library,
///  creates the wrapper package's native context,
///  and binds the production planted guard host.
/// Why:
///  The real command needs no test stand-in and no shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const host = { runPodman: runCommand, createNativeContext, runPlantedControls };
/// ```
#[derive(Debug, Default)]
pub struct ProductionPlantedControlsHost;

/// Build the production host value.
impl ProductionPlantedControlsHost {
    /// Create the production host.
    pub fn new() -> ProductionPlantedControlsHost {
        return ProductionPlantedControlsHost;
    }
}

/// Production effects through the shared supervisor and native scratch helper.
impl PlantedControlsCommandHost for ProductionPlantedControlsHost {
    /// Run Podman with captured output and map a refusal to a verification error.
    fn run_podman(
        &mut self,
        args: &[String],
    ) -> Result<CommandOutcome, PlantedEvidenceError> {
        let request: CommandRequest<'_> = CommandRequest {
            program: "podman",
            args,
            capture: true,
            allow_failure: false,
            environment: None,
            deadline: None,
        };
        return match run_command(&request) {
            Ok(outcome) => Ok(outcome),
            Err(error) => {
                return Err(PlantedEvidenceError::verification(String::from(
                    error.message(),
                )));
            }
        };
    }

    /// Create a context under the wrapper package's shared scratch folder.
    fn create_context(
        &mut self,
        prefix: &str,
    ) -> Result<Box<dyn PlantedControlsContext>, PlantedEvidenceError> {
        return match create_native_context(prefix) {
            Ok(native) => Ok(Box::new(NativeCommandContext {
                native,
            })),
            Err(error) => Err(PlantedEvidenceError::from_io(&error)),
        };
    }

    /// Run the serial planted control table through the production guard host.
    fn run_planted_controls(
        &mut self,
        setting: &PlantedControlSetting,
        stdout: &mut dyn Write,
    ) -> Result<(), PlantedEvidenceError> {
        let mut host: NativePlantedGuardHost<'_> = NativePlantedGuardHost::new(stdout);
        return run_control_table(&mut host, setting);
    }
}
