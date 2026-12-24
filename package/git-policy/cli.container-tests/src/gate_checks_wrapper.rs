//! What:
//!  The dispatch adapter of the gate checks port group.
//! Why:
//!  One command line selects a ported operation and one injected layer record supplies the command,
//!  check,
//!  test-selection and test-base run layers written separately;
//!  an unbound layer refuses every operation and never accepts without running.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // async function dispatch(command, layers, environment, println, printError): Promise<number>
//! ```

/// Import ordered maps for the child environment handed to commands.
use std::collections::BTreeMap;
/// Import `fmt` for the dispatch error's sentence.
use std::fmt;
/// Import `Future` for the wrapper pair layer future.
use std::future::Future;
/// Import `Pin` and `Box` for the boxed pair layer future.
use std::pin::Pin;

/// Import the caps and operation types.
use crate::gate_checks_caps::ScopeCaps;
/// Import the command layer trait.
///
/// What:
///  `GateCommandLayer` is the one-method trait that runs a gate command (here systemd-run)
///  and answers its streams and status;
///  its sibling `TestBaseLayers` is the base image's command trait.
/// Why:
///  the checks start step runs through this trait,
///  so a control can script its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateCommandLayer } from './gate-checks-command.ts';
/// ```
use crate::gate_checks_command::GateCommandLayer;
/// Import the verification refusal type.
///
/// What:
///  `NativeVerificationError` is one refusal with its recorded class name and sentence;
///  its sibling `CargoMutantsToolingError` is the mutation engine's refusal class.
/// Why:
///  a gate check pair refusal is this type,
///  and the wrapper error names its class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use crate::gate_checks_error::NativeVerificationError;
/// Import the pair runner and its layer trait and options.
///
/// What:
///     `GateCheckRunLayers` is the two-method layer the pair runner awaits,
///     `GateChecksOptions` are the bounds and folders one pair run takes,
///     and `run_gate_checks` is the tested pair runner;
///     their siblings are the start-checks and test-base steps declared beside them.
/// Why:
///     the wrapper dispatch calls this pair runner for the check operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateChecks } from './gate-checks-pair.ts';
/// ```
use crate::gate_checks_pair::{
    GateCheckRunLayers,
    GateChecksOptions,
    run_gate_checks,
};
/// Import the pass-one step and its types.
///
/// What:
///     `PassOne` is the record of one pass-one run,
///     `PassOneInput` is the command,
///     selection and folder it takes,
///     `TestSelectionArguments` is the trait that turns a filterset into selected-test words,
///     and `pass_one_for` runs the step;
///     their sibling is the selection trait's production adapter.
/// Why:
///     the wrapper dispatch runs the pass-one step for the operation that selects tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passOneFor } from './gate-checks-pass-one.ts';
/// ```
use crate::gate_checks_pass_one::{
    PassOne,
    PassOneInput,
    TestSelectionArguments,
    pass_one_for,
};
/// Import the start-checks step and its types.
///
/// What:
///     `StartChecksError` is the refusal or unexpected failure one start answers,
///     `StartChecksInput` is one start's units,
///     paths and caps,
///     and `start_checks_beside_gate` is the tested start;
///     their sibling `StartedChecks` is what a started run holds.
/// Why:
///     the wrapper dispatch starts the checks for the start operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startChecksBesideGate } from './gate-checks-start.ts';
/// ```
use crate::gate_checks_start::{
    StartChecksError,
    StartChecksInput,
    start_checks_beside_gate,
};
/// Import the two base image entry points.
///
/// What:
///     `ensure_test_base` ensures the gate's base image and answers its resolved reference and local copy,
///     and `ensure_end_to_end_base` does the same for the end-to-end base derived from it;
///     their sibling is the scripted test base layer.
/// Why:
///     the wrapper dispatch calls the matching one for its base and base-end-to-end operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureEndToEndBase, ensureTestBase } from './gate-checks-test-base.ts';
/// ```
use crate::gate_checks_test_base::{
    ensure_end_to_end_base,
    ensure_test_base,
};
/// Import the download control step and its error type.
///
/// What:
///     `DownloadControlError` is the verification,
///     tooling or base error a control failure answers,
///     and `run_download_control` runs the control that the gate base image downloads nothing;
///     their sibling is the base image entry point above.
/// Why:
///     the wrapper dispatch runs the download control for that operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDownloadControl } from './gate-checks-test-base-download-control.ts';
/// ```
use crate::gate_checks_test_base_download_control::{
    DownloadControlError,
    run_download_control,
};
/// Import the resolved base image record and the base record.
///
/// What:
///     `PulledCachyos` is the resolved CachyOS image and the ID of its local copy,
///     and `TestBase` is the resolved base image record;
///     their sibling is the derived end-to-end base record.
/// Why:
///     the wrapper dispatch passes one between the base ensure step and the answer it prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PulledCachyos, TestBase } from './gate-checks-test-base-image.ts';
/// ```
use crate::gate_checks_test_base_image::{
    PulledCachyos,
    TestBase,
};
/// Import the test base layer trait,
/// its error type and its locations.
///
/// What:
///     `TestBaseLayers` is the trait that runs base image commands and creates build contexts,
///     `TestBaseError` keeps a verification refusal apart from a filesystem error,
///     and `TestBaseLocations` are the paths a layer is built from;
///     their sibling is the scripted layer the controls hand in.
/// Why:
///     the wrapper dispatch takes a layer record that includes this trait,
///     and the error enum holds its failure type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TestBaseLayers } from './gate-checks-test-base-layers.ts';
/// ```
use crate::gate_checks_test_base_layers::{
    TestBaseError,
    TestBaseLayers,
    TestBaseLocations,
};
/// Import the two CLI readers that turn parsed flags into the limits and caps.
///
/// What:
///     `ensure_limits_from_cli` reads the container limits from the parsed flags,
///     and `start_caps_from_cli` reads the scope caps the started units run under;
///     their sibling `CheckWrapperCli` holds the flags they read.
/// Why:
///     the wrapper dispatch hands both to the start-checks step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureLimitsFromCli, startCapsFromCli } from './gate-checks-wrapper-cli.ts';
/// ```
use crate::gate_checks_wrapper_cli::{
    ensure_limits_from_cli,
    start_caps_from_cli,
};

/// Re-export the clap command line types for callers of the wrapper.
pub use crate::gate_checks_wrapper_cli::{
    CheckWrapperCli,
    CheckWrapperCommand,
};
/// Re-export the unbound layer record and its refusal sentence.
pub use crate::gate_checks_wrapper_unbound::{
    UNBOUND_LAYER_MESSAGE,
    UnboundLayers,
};

/// The pair request one wrapper invocation hands its layer record.
#[derive(Debug)]
pub struct PairRunRequest<'a> {
    /// How long each check may run before its own stop.
    pub deadline_milliseconds: u64,
    /// How long past that bound the wrapper waits for a check that ignores it.
    pub stop_grace_milliseconds: u64,
    /// The gate task arguments after the wrapper's own options.
    pub gate_arguments: &'a [String],
}

/// Every layer the wrapper dispatches to.
///
/// What:
///  `CheckWrapperLayers` joins the four layer traits one binding must supply
///  and lets a live binding replace the pair operation with its assembled gate run;
///  its sibling separate arguments would let one command run with an incomplete set.
/// Why:
///  the adapter takes one record of actual run layers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckWrapperLayers = GateCheckRunLayers & GateCommandLayer & TestSelectionArguments & TestBaseLayers;
/// ```
pub trait CheckWrapperLayers:
    GateCheckRunLayers + GateCommandLayer + TestSelectionArguments + TestBaseLayers
{
    /// Run the pair operation through the scripted check layers by default.
    fn run_pair<'a>(
        &'a self,
        request: &'a PairRunRequest<'a>,
        print_out: &'a mut dyn FnMut(&str),
        _print_error: &'a mut dyn FnMut(&str),
    ) -> Pin<Box<dyn Future<Output = Result<(), CheckWrapperError>> + 'a>> {
        let options = GateChecksOptions {
            deadline_milliseconds: request.deadline_milliseconds,
            stop_grace_milliseconds: request.stop_grace_milliseconds,
        };
        return Box::pin(async move {
            let _gate_arguments = request.gate_arguments;
            match run_gate_checks(self, options, print_out).await {
                Ok(()) => return Ok(()),
                Err(error) => return Err(CheckWrapperError::Pair(error)),
            }
        });
    }

    /// Answer the repository locations this layer runs against.
    fn test_base_locations(&self) -> TestBaseLocations {
        return TestBaseLocations::in_this_repository();
    }
}

/// The unbound record keeps the scripted default pair operation.
impl CheckWrapperLayers for UnboundLayers {}

/// What one wrapper invocation may fail with.
///
/// What:
///  `CheckWrapperError` keeps each ported operation's own failure type;
///  its sibling a single string would lose the refusal class name.
/// Why:
///  the command prints each sentence through the same boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckWrapperError = NativeVerificationError | StartChecksError | CargoMutantsToolingError | TestBaseError | DownloadControlError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckWrapperError {
    /// A gate check pair refusal.
    Pair(/** The refusal with its class name and sentence. */ NativeVerificationError),
    /// A checks start failure.
    Start(
        /** The start's refusal or unexpected failure with its own class name. */ StartChecksError,
    ),
    /// A pass-one tooling refusal.
    PassOne {
        /// The tooling refusal sentence.
        message: String,
    },
    /// A test base failure.
    TestBase(
        /** The base image refusal keeping a verification refusal apart from a filesystem error. */
        TestBaseError,
    ),
    /// A download control failure.
    Download(/** The control's verification tooling or base refusal. */ DownloadControlError),
    /// An assembled live gate refusal with its captured class name and sentence.
    Live {
        /// The TypeScript-style error class name.
        name: String,
        /// The refusal sentence.
        message: String,
    },
}

/// Methods that name and read one wrapper failure.
impl CheckWrapperError {
    /// Answer the TypeScript-style error class name.
    pub fn name(&self) -> &str {
        return match self {
            Self::Pair(_) => "NativeVerificationError",
            Self::Start(error) => error.name(),
            Self::PassOne {
                ..
            } => "CargoMutantsToolingError",
            Self::TestBase(error) => error.name(),
            Self::Download(error) => error.name(),
            Self::Live {
                name,
                ..
            } => name.as_str(),
        };
    }

    /// Answer the error message text.
    pub fn message(&self) -> String {
        return match self {
            Self::Pair(error) => String::from(error.message()),
            Self::Start(error) => error.message(),
            Self::PassOne {
                message,
            } => message.clone(),
            Self::TestBase(error) => error.message(),
            Self::Download(error) => error.message(),
            Self::Live {
                message,
                ..
            } => message.clone(),
        };
    }
}

/// Render the wrapper failure as its sentence.
impl fmt::Display for CheckWrapperError {
    /// Write the error's sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// Mark the wrapper failure as a standard error value.
impl std::error::Error for CheckWrapperError {}

/// Dispatch one parsed wrapper command to the injected run layers.
///
/// What:
///  calls exactly the layer methods the selected operation needs,
///  prints the lines that operation prints,
///  and returns the status the operation answers;
///  no branch returns success without calling its layer.
/// Why:
///  the integration session binds actual run layers without changing parsing or dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function dispatch(command, layers, environment, println, printError): Promise<number>
/// ```
pub async fn dispatch_check_wrapper<L: CheckWrapperLayers + ?Sized>(
    cli: &CheckWrapperCli,
    layers: &L,
    environment: &BTreeMap<String, String>,
    print_out: &mut dyn FnMut(&str),
    print_error: &mut dyn FnMut(&str),
) -> Result<i32, CheckWrapperError> {
    match &cli.command {
        CheckWrapperCommand::Pair {
            deadline_milliseconds,
            stop_grace_milliseconds,
            gate_arguments,
        } => {
            let request = PairRunRequest {
                deadline_milliseconds: *deadline_milliseconds,
                stop_grace_milliseconds: *stop_grace_milliseconds,
                gate_arguments: gate_arguments.as_slice(),
            };
            match layers.run_pair(&request, print_out, print_error).await {
                Ok(()) => {
                    return Ok(0);
                }
                Err(error) => {
                    return Err(error);
                }
            }
        }
        CheckWrapperCommand::StartChecks {
            gate_unit,
            gate_log,
            commit,
            worktree_path,
            ..
        } => {
            let caps: Option<ScopeCaps> = start_caps_from_cli(&cli.command);
            let input = StartChecksInput {
                gate_unit: gate_unit.as_str(),
                gate_log: gate_log.as_str(),
                commit: commit.as_str(),
                worktree_path: worktree_path.as_str(),
                caps: caps.as_ref(),
            };
            match start_checks_beside_gate(&input, layers, print_out) {
                Ok(_started) => {
                    return Ok(0);
                }
                Err(error) => {
                    return Err(CheckWrapperError::Start(error));
                }
            }
        }
        CheckWrapperCommand::PassOne {
            crate_directory,
            scopes,
            command,
        } => {
            let input = PassOneInput {
                crate_directory: crate_directory.as_str(),
                scopes: scopes.as_slice(),
                command: command.as_slice(),
            };
            let answer: PassOne = match pass_one_for(&input, layers) {
                Ok(value) => value,
                Err(error) => {
                    return Err(CheckWrapperError::PassOne {
                        message: error.message().to_string(),
                    });
                }
            };
            print_out(answer.filterset.as_str());
            return Ok(0);
        }
        CheckWrapperCommand::EnsureTestBase {
            memory,
            cpus,
            pids_limit,
        } => {
            let limits = ensure_limits_from_cli(memory, *cpus, *pids_limit);
            let locations: TestBaseLocations = layers.test_base_locations();
            let mut warn = |line: &str| {
                (*print_error)(line);
            };
            let answer: TestBase = match ensure_test_base(
                &limits,
                Option::<&PulledCachyos>::None,
                &locations,
                layers,
                &mut warn,
            ) {
                Ok(value) => value,
                Err(error) => {
                    return Err(CheckWrapperError::TestBase(error));
                }
            };
            print_out(answer.tag.as_str());
            return Ok(0);
        }
        CheckWrapperCommand::EnsureEndToEndBase {
            memory,
            cpus,
            pids_limit,
        } => {
            let limits = ensure_limits_from_cli(memory, *cpus, *pids_limit);
            let locations: TestBaseLocations = layers.test_base_locations();
            let mut warn = |line: &str| {
                (*print_error)(line);
            };
            let answer: TestBase = match ensure_end_to_end_base(
                &limits,
                Option::<&PulledCachyos>::None,
                &locations,
                layers,
                &mut warn,
            ) {
                Ok(value) => value,
                Err(error) => {
                    return Err(CheckWrapperError::TestBase(error));
                }
            };
            print_out(answer.tag.as_str());
            return Ok(0);
        }
        CheckWrapperCommand::DownloadControl {
            arguments,
        } => {
            let locations: TestBaseLocations = layers.test_base_locations();
            match run_download_control(
                arguments.as_slice(),
                environment,
                &locations,
                layers,
                print_out,
                print_error,
            ) {
                Ok(status) => {
                    return Ok(status);
                }
                Err(error) => {
                    return Err(CheckWrapperError::Download(error));
                }
            }
        }
    }
}

/// The stdout line printer used by the standalone wrapper binary.
pub fn print_out_line(line: &str) -> std::io::Result<()> {
    return crate::gate_checks_main::print_line_to(line, &mut std::io::stdout());
}

/// The stderr line printer used by the standalone wrapper binary.
pub fn print_error_line(line: &str) -> std::io::Result<()> {
    return crate::gate_checks_main::print_line_to(line, &mut std::io::stderr());
}

/// The line the pair command prints when both checks passed.
pub use crate::gate_checks_pair::CLIPPY_PASSED_LINE as WRAPPER_PASSED_LINE;

/// Shared scripted layers for the wrapper controls.
#[cfg(test)]
#[path = "gate_checks_wrapper_test_layers.rs"]
mod test_layers;

/// Sidecar controls for parsing and dispatching the wrapper commands.
#[cfg(test)]
#[path = "gate_checks_wrapper_tests.rs"]
mod tests;

/// Sidecar controls for the remaining wrapper dispatch branches.
#[cfg(test)]
#[path = "gate_checks_wrapper_more_tests.rs"]
mod more_tests;
