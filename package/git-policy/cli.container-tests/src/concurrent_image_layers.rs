//! What:
//!  The injected command and context layer of the concurrent image runner.
//! Why:
//!  Base image commands move through the existing `TestBaseLayers` trait,
//!  while vendoring adds one typed method so tests can record it inertly;
//!  production uses the shared process supervisor and the existing vendor module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Layers = TestBaseLayers & { vendorLockedDependencies(context): Promise<void> };
//! ```

/// Import the ordered environment map.
///
/// What:
///     `BTreeMap` owns explicit child environment pairs in key order;
///     its sibling `HashMap` has no stable iteration order.
/// Why:
///     production passes the process environment and tests record selected values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use std::collections::BTreeMap;

/// Import borrowed and owned path types.
///
/// What:
///     `Path` borrows a directory path and `PathBuf` owns one;
///     its sibling `OsString` does not distinguish path components.
/// Why:
///     the layer remembers its working folder and scratch base while accepting borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import duration for optional command bounds.
///
/// What:
///     `Duration` is a time span;
///     its sibling `u64` would not name the unit.
/// Why:
///     test base requests carry optional millisecond bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// deadlineMilliseconds?: number
/// ```
use std::time::Duration;

/// Import the verification refusal type.
///
/// What:
///     `NativeVerificationError` carries the sentence handed to the test base callers;
///     its sibling `ConcurrentImageError` would wrap a layer error twice.
/// Why:
///     `TestBaseLayers` reports refused starts and unreadable output as this error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::gate_checks_error::NativeVerificationError;

/// Import the step naming helper for refusal sentences.
///
/// What:
///     `step_name_of` joins the program and first argument as the TypeScript refusals do.
/// Why:
///     a failed program lookup names the same step as a failed start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = args[0] === undefined ? command : `${command} ${args[0]}`;
/// ```
use crate::gate_checks_command::step_name_of;

/// Import the test base layer records and trait.
///
/// What:
///     `TestBaseLayers` is the existing injected command seam of the derived base handles;
///     its sibling a second runner trait would duplicate that seam.
/// Why:
///     the runner reuses the derived test base handles for pull,
///     inspect and build decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // testBaseLayers.runCommand / createNativeContext
/// ```
use crate::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
};

/// Import the shared supervisor runner and capture mode.
///
/// What:
///     `run_command` runs one shell-free command through `starting-and-watching-programs`;
///     its sibling `std::process::Command::output` bypasses the shared bounded runner.
/// Why:
///     program control must use the shared supervisor and keep the capture limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runCommand({ command, args, capture, allowFailure, deadlineMilliseconds })
/// ```
use crate::fuzz_command_process::{
    CaptureMode,
    NO_DEADLINE,
    run_command,
};

/// Import the ordered runtime record of one command.
///
/// What:
///     `FuzzCommandRuntime` bundles environment,
///     working folder and output sink;
///     its sibling separate parameters would spread one context across every call.
/// Why:
///     the shared runner takes one runtime record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runtime = { environment, workingDirectory, output };
/// ```
use crate::fuzz_command_runtime::FuzzCommandRuntime;

/// Import the output sink implementations and line helper.
///
/// What:
///     `ProcessOutput` forwards child streams to the process streams,
///     and `FuzzCommandOutput` is the sink trait;
///     their siblings `println!` avoid the shared composition point.
/// Why:
///     production child output reaches the terminal in the order the runner emits it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write; process.stderr.write;
/// ```
use crate::fuzz_command_output::ProcessOutput;

/// Import executable lookup for injected PATH environments.
///
/// What:
///     `executable` resolves one program against the child environment's PATH;
///     its sibling a raw program name would ignore an injected PATH.
/// Why:
///     production and typed callers can state the environment their children search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn searches process.env.PATH
/// ```
use crate::fuzz_options_inputs::executable;

/// Import the snapshot module's error type.
///
/// What:
///     `SourceSnapshotError` is returned by the existing vendor call;
///     its sibling `NativeVerificationError` would be wrapped a second time.
/// Why:
///     the vendor method propagates the vendor module's exact refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeVerificationError from cargo vendor
/// ```
use crate::source_snapshot_error::SourceSnapshotError;

/// Import the existing Cargo vendoring entry with injected program and working folder.
///
/// What:
///     `vendor_locked_dependencies_with_program` and `VendorOptions` run `cargo vendor`;
///     its sibling a local implementation would duplicate the mapping rewrite and refusals.
/// Why:
///     production reuses the captured vendor module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // vendorLockedDependencies({ context })
/// ```
use crate::source_snapshot_vendor::{
    VendorOptions,
    vendor_locked_dependencies_for_manifests,
};

/// The type whose instances the runner calls for external effects.
///
/// What:
///  extends `TestBaseLayers` with one vendoring call;
///  its sibling only `TestBaseLayers` would force the runner to invoke real Cargo in tests.
/// Why:
///  the runner needs every external command and context creation injectable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConcurrentImageLayers = TestBaseLayers & {
///   vendorLockedDependencies(context: string): Promise<void>;
/// };
/// ```
pub trait ConcurrentImageLayers: TestBaseLayers {
    /// Vendor the snapshot's locked registry dependencies into one build context.
    fn vendor_dependencies(
        &self,
        context: &Path,
        working_directory: &Path,
        extra_manifest: Option<&str>,
    ) -> Result<(), SourceSnapshotError>;
}

/// The production layer backed by the shared supervisor and existing vendor module.
///
/// What:
///  remembers the inherited environment,
///  working folder and scratch base for commands and contexts;
///  its sibling a stateless layer would read process state in the middle of a run.
/// Why:
///  the CLI constructs one layer from the process environment and directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layers = { runCommand, createNativeContext, vendorLockedDependencies };
/// ```
pub struct ProductionConcurrentImageLayers {
    /// Environment inherited by commands whose request names none.
    environment: BTreeMap<String, String>,
    /// Working folder of every child command and volume path resolution.
    working_directory: PathBuf,
    /// Parent folder under which disposable build contexts are made.
    scratch_base: PathBuf,
}

/// What:
///  `impl ProductionConcurrentImageLayers` builds the production layer from one environment,
///  working folder and scratch base;
///  its sibling a constructor reading the process state would pin every test to the host it runs on.
/// Why:
///  the CLI entry and its controls state their own environment through one constructor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layers: ProductionConcurrentImageLayers = { environment, workingDirectory, scratchBase };
/// ```
impl ProductionConcurrentImageLayers {
    /// Build the production layer from a stated environment,
    /// working folder and scratch base.
    ///
    /// What:
    ///  stores owned copies of the three inputs;
    ///  its sibling borrowing them would tie the layer to caller temporaries.
    /// Why:
    ///  the CLI entry and tests can state their environment without reading process state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const layers = { environment, workingDirectory, scratchBase };
    /// ```
    pub fn new(
        environment: BTreeMap<String, String>,
        working_directory: PathBuf,
        scratch_base: PathBuf,
    ) -> Self {
        return Self {
            environment,
            working_directory,
            scratch_base,
        };
    }
}

/// Describe the generic start refusal for one resolved or unresolved program.
fn start_refusal(
    program: &str,
    args: &[String],
) -> NativeVerificationError {
    let step: String = step_name_of(program, args);
    return NativeVerificationError::new(format!(
        "{step} could not start or its output could not be read."
    ));
}

/// Run one command through the shared supervisor for the production layer.
impl TestBaseLayers for ProductionConcurrentImageLayers {
    /// Run one shell-free command and return its captured or inherited outcome.
    fn run_command(
        &self,
        request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        let effective_environment: &BTreeMap<String, String> =
            match request.environment.as_ref() {
                Some(given) => given,
                None => &self.environment,
            };
        let program_path: PathBuf = match Path::new(request.program.as_str()).is_absolute() {
            true => PathBuf::from(request.program.as_str()),
            false => {
                let path_text: Option<&str> =
                    effective_environment.get("PATH").map(String::as_str);
                match executable(
                    request.program.as_str(),
                    path_text,
                    self.working_directory.as_path(),
                ) {
                    Ok(found) => found,
                    Err(_error) => {
                        return Err(start_refusal(
                            request.program.as_str(),
                            request.args.as_slice(),
                        ));
                    }
                }
            }
        };
        let program_text: String = program_path.to_string_lossy().into_owned();
        let deadline: Duration = match request.deadline_milliseconds {
            Some(milliseconds) => Duration::from_millis(milliseconds),
            None => NO_DEADLINE,
        };
        let mode: CaptureMode = match request.capture {
            true => CaptureMode::Capture,
            false => CaptureMode::Forward,
        };
        let mut output = ProcessOutput;
        let mut runtime = FuzzCommandRuntime {
            environment: effective_environment,
            working_directory: self.working_directory.as_path(),
            output: &mut output,
        };
        let outcome = match run_command(
            &mut runtime,
            program_text.as_str(),
            request.args.as_slice(),
            mode,
            true,
            deadline,
        ) {
            Ok(finished) => finished,
            Err(error) => {
                return Err(NativeVerificationError::new(error.message()));
            }
        };
        let captured_stdout: String = match request.capture {
            true => outcome.stdout,
            false => String::new(),
        };
        let captured_stderr: String = match request.capture {
            true => outcome.stderr,
            false => String::new(),
        };
        return Ok(TestBaseCommandOutcome {
            status: outcome.status,
            signal: outcome.signal,
            stdout: captured_stdout,
            stderr: captured_stderr,
        });
    }

    /// Make one disposable context directory under the layer's scratch base.
    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        if let Err(error) = std::fs::create_dir_all(self.scratch_base.as_path()) {
            return Err(NativeVerificationError::new(error.to_string()));
        }
        let directory = match tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(self.scratch_base.as_path())
        {
            Ok(made) => made,
            Err(error) => {
                return Err(NativeVerificationError::new(error.to_string()));
            }
        };
        return Ok(BuildContext::new(directory));
    }
}

/// Vendor locked dependencies through the existing module.
impl ConcurrentImageLayers for ProductionConcurrentImageLayers {
    /// Run `cargo vendor` in one context and write its offline mapping.
    fn vendor_dependencies(
        &self,
        context: &Path,
        working_directory: &Path,
        extra_manifest: Option<&str>,
    ) -> Result<(), SourceSnapshotError> {
        let options: VendorOptions = VendorOptions::default();
        return vendor_locked_dependencies_for_manifests(
            context,
            &options,
            working_directory,
            Path::new("cargo"),
            extra_manifest,
            None,
        );
    }
}
