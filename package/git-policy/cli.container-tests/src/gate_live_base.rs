//! What:
//!  The real execution layers the gate checks wrapper binds in production:
//!  commands of the test base helpers,
//!  disposable build contexts,
//!  gate commands and pass-one test selection.
//! Why:
//!  The ported gate checks operations take their effects through traits,
//!  so one reusable `LiveBase` value supplies every real layer while controls keep inert layers.
//!  Commands come from the shared base image runner and supervisor,
//!  and test selection comes from the shared mutation engine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const layers = { runCommand, createNativeContext, runGateCommand, selectTestsArguments };
//! ```

/// Import filesystem creation for the context base folder.
///
/// What:
///     `std::fs` creates the parent directory `mkdtemp` expects;
///     its sibling `tokio::fs` would need a runtime the synchronous trait method lacks.
/// Why:
///     the TypeScript creates the scratch base recursively before making a context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// ```
use std::fs;
/// Import path types for the context base.
///
/// What:
///     `Path` and `PathBuf` hold borrowed and owned filesystem paths;
///     their sibling `String` would lose path semantics.
/// Why:
///     a reusable `LiveBase` owns the base folder it makes build contexts under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // base: string
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the wait duration for a command deadline.
///
/// What:
///     `Duration` is a non-negative time span;
///     its sibling `Instant` is a clock reading rather than a length.
/// Why:
///     test base requests carry milliseconds that the shared runner takes as a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: number
/// ```
use std::time::Duration;

/// Import the shared base image command request,
/// outcome and runner.
///
/// What:
///     `CommandRequest`,
///     `CommandOutcome` and `run_command` execute one complete argument array
///     with the shared program watch library and capture handling;
///     their sibling `std::process::Command` would lack the shared bounded start and wait.
/// Why:
///     `TestBaseLayers::run_command` is the seam over this existing runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand, type CommandOutcome } from './native-verification-process.ts';
/// ```
use crate::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
    run_command,
};
/// Import the default gate command layer backed by the shared supervisor.
///
/// What:
///     `DefaultGateCommandLayer` maps one gate request to the scope client start;
///     its sibling a second local process wrapper would duplicate supervisor behavior.
/// Why:
///     the live layer reuses the already ported bounded gate command runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommand } from './native-gate-run.ts';
/// ```
use crate::gate_checks_command::{
    DefaultGateCommandLayer,
    GateCommandLayer,
    GateCommandOutcome,
    GateCommandRequest,
};
/// Import the verification refusal type the test base layer returns.
///
/// What:
///     `NativeVerificationError` carries one refusal sentence;
///     its sibling `BaseImageCommandError` carries extra class names the trait signature cannot expose.
/// Why:
///     failed base image commands cross `TestBaseLayers` as this error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::gate_checks_error::NativeVerificationError;
/// Import the pass-one selection trait.
///
/// What:
///     `TestSelectionArguments` exposes `select_tests_arguments` to pass one;
///     its sibling a local wrapper would make the live layer omit the trait.
/// Why:
///     `LiveBase` implements the same seam the wrapper dispatches through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type TestSelectionArguments = { select_tests_arguments(command, filterset) };
/// ```
use crate::gate_checks_pass_one::TestSelectionArguments;
/// Import the test base layer trait,
/// records and path layout.
///
/// What:
///     `TestBaseLayers`,
///     `BuildContext`,
///     `TestBaseLocations`,
///     `TestBaseCommandRequest` and
///     `TestBaseCommandOutcome` describe the effects and records of the base image helpers;
///     their sibling free functions would hardcode the real runner everywhere.
/// Why:
///     the live layer supplies disposable build contexts under the package scratch base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type TestBaseLayers = { runCommand(...); createNativeContext(...) };
/// ```
use crate::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
    TestBaseLocations,
};
/// Import the shared tooling error type for selection refusals.
///
/// What:
///     `CargoMutantsToolingError` carries the exact `--filterset` refusal sentence;
///     its sibling `CampaignFilesError` comes from the older duplicate selection helper.
/// Why:
///     the trait signature and shared pass-one code use this error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the canonical shared test selection command rewrite.
///
/// What:
///     `select_tests_arguments` inserts `--cargo-test-arg=--filterset=` and
///     `--cargo-test-arg=--no-tests=pass` before the first bare `--`;
///     its sibling in `campaign_files_build` trims with Rust rules and returns a different error type.
/// Why:
///     the gateway must call the same shared implementation the mutation engine uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectTestsArguments } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_pass_commands::select_tests_arguments as canonical_select_tests_arguments;

/// The real execution layers of the gate checks wrapper.
///
/// What:
///     `LiveBase` owns the base folder under which disposable build contexts are made
///     and implements the test base,
///     test selection and gate command traits;
///     its sibling the unbound layers refuses every operation instead of running one.
/// Why:
///     one reusable value lets the wrapper binary run production commands without
///     keeping separate adapters for each trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiveBase = { contextBase: string; runCommand; createNativeContext; runGateCommand; selectTestsArguments };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveBase {
    /// The directory under which one build context folder is created.
    context_base: PathBuf,
}

/// Methods that build a live layer for a chosen scratch base.
impl LiveBase {
    /// Build the live layer for this repository's package scratch folder.
    ///
    /// What:
    ///     reads the repository locations and uses the package's `.monochromatic` scratch base;
    ///     its sibling with an explicit folder lets controls point at a disposable folder.
    /// Why:
    ///     the wrapper binary in this checkout creates contexts where the TypeScript does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const live = new LiveBase(join(import.meta.dirname, '..', 'node_modules', '.monochromatic'));
    /// ```
    pub fn new() -> Self {
        // What: `locations` derives the package directory and repository root for this checkout.
        // Why:  The build context base hangs under the package directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const locations = TestBaseLocations.inThisRepository();
        // ```
        let locations: TestBaseLocations = TestBaseLocations::in_this_repository();
        // What: returns the live layer bound to that package scratch base.
        // Why:  Production callers get the TypeScript's default scratch location.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new LiveBase(locations.buildContextBase());
        // ```
        return Self {
            // What: `build_context_base` owns the `node_modules/.monochromatic` path.
            // Why:  The layer creates contexts there without touching other package paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // contextBase: locations.buildContextBase()
            // ```
            context_base: locations.build_context_base(),
        };
    }

    /// Build the live layer with an explicit build context base.
    ///
    /// What:
    ///     takes the owned `PathBuf` the layer creates contexts under;
    ///     its sibling borrowing a `&Path` would tie the layer to the caller's temporary.
    /// Why:
    ///     controls give a disposable scratch base so no run leaves a context in the checkout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const live = new LiveBase(scratchBase);
    /// ```
    pub fn with_context_base(context_base: PathBuf) -> Self {
        // What: returns the layer holding that owned base path.
        // Why:  `create_build_context` reads it on each call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { contextBase: context_base };
        // ```
        return Self {
            // What: `context_base` is the caller's owned directory path.
            // Why:  The layer outlives the call that built it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // contextBase: context_base
            // ```
            context_base,
        };
    }

    /// Lend the configured build context base.
    ///
    /// What:
    ///     returns a borrowed `Path` to the stored folder;
    ///     its sibling returning `PathBuf` would copy the path on every read.
    /// Why:
    ///     controls check where contexts are placed before and after a run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// live.contextBase
    /// ```
    pub fn context_base(&self) -> &Path {
        // What: returns the stored path borrowed from this layer.
        // Why:  Callers compare or join it without taking ownership.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.contextBase;
        // ```
        return self.context_base.as_path();
    }
}

/// Build a live layer for this repository's package scratch base by default.
impl Default for LiveBase {
    /// Answer the default live layer.
    ///
    /// What:
    ///     delegates to `LiveBase::new`;
    ///     its sibling an intrinsic value would duplicate the location derivation.
    /// Why:
    ///     callers can name `LiveBase` as the default production layer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // default LiveBase
    /// ```
    fn default() -> Self {
        // What: returns the repository-bound live layer.
        // Why:  No caller-specific base is given.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new LiveBase(defaultScratchBase);
        // ```
        return Self::new();
    }
}

/// Run base image commands and make contexts through the live layer.
impl TestBaseLayers for LiveBase {
    /// Run one base image command with the shared base image runner.
    ///
    /// What:
    ///     converts the layer request into the existing `CommandRequest`,
    ///     runs it through `base_image_command_process::run_command`,
    ///     and returns its status,
    ///     signal and captured streams;
    ///     its sibling a direct child spawn would skip the shared bounded wait.
    /// Why:
    ///     the test base helpers share one execution path with the base image commands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async runCommand({ command, args, capture, env, deadlineMilliseconds }) {
    ///   const outcome = await runCommand({ command, args, capture, allowFailure: true, env, deadlineMilliseconds });
    ///   return { status: outcome.status, signal: outcome.signal, stdout: outcome.stdout, stderr: outcome.stderr };
    /// }
    /// ```
    fn run_command(
        &self,
        request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        // What: `deadline` converts optional milliseconds into the shared runner's duration.
        // Why:  The shared runner takes a duration rather than plain milliseconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = request.deadlineMilliseconds === undefined ? undefined : request.deadlineMilliseconds;
        // ```
        let deadline: Option<Duration> = request
            .deadline_milliseconds
            .map(|milliseconds| return Duration::from_millis(milliseconds));
        // What: `command_request` is the existing base image runner request record.
        // Why:  It carries all request fields without a shell command string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const commandRequest = { program: request.program, args: request.args, capture: request.capture, allow_failure: true, environment: request.environment, deadline };
        // ```
        let command_request = CommandRequest {
            // What: borrows the program text from the layer request.
            // Why:  The runner needs the program only during this call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // program: request.program
            // ```
            program: request.program.as_str(),
            // What: borrows the complete argument array.
            // Why:  Each argument stays whole for the child process.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // args: request.args
            // ```
            args: request.args.as_slice(),
            // What: carries whether both output streams are captured.
            // Why:  Uncapped inherited output stays with the caller's terminal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // capture: request.capture
            // ```
            capture: request.capture,
            // What: lets the shared runner return a nonzero exit as an outcome.
            // Why:  `run_command_checked` decides whether nonzero is a refusal for this layer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // allowFailure: true
            // ```
            allow_failure: true,
            // What: borrows the explicit environment map, or nothing to inherit.
            // Why:  The child sees exactly the caller's pairs when one is supplied.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // env: request.environment
            // ```
            environment: request.environment.as_ref(),
            // What: carries the optional per-command deadline.
            // Why:  A bounded query stops its whole process tree at this time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // deadlineMilliseconds: deadline
            // ```
            deadline,
        };
        // What: `outcome` is the shared runner's answer or refusal.
        // Why:  Its fields map directly to the layer's outcome record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = await baseImageRunCommand(commandRequest);
        // ```
        let outcome: CommandOutcome = match run_command(&command_request) {
            Ok(answered) => answered,
            Err(error) => {
                // What: returns the refusal sentence as a verification error.
                // Why:  The trait's error type carries the sentence for callers.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new NativeVerificationError(error.message);
                // ```
                return Err(NativeVerificationError::new(error.message()));
            }
        };
        // What: returns the layer outcome with the runner's status, signal and streams.
        // Why:  Callers inspect status and signal exactly as the TypeScript does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { status: outcome.status, signal: outcome.signal, stdout: outcome.stdout, stderr: outcome.stderr };
        // ```
        return Ok(TestBaseCommandOutcome {
            // What: carries the exit code when the child exited by itself.
            // Why:  Refusals print the status or `none`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // status: outcome.status
            // ```
            status: outcome.status,
            // What: carries the signal name when a signal ended the child.
            // Why:  Refusals print the signal or `none`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // signal: outcome.signal
            // ```
            signal: outcome.signal,
            // What: carries the captured standard output text.
            // Why:  Inspect and resolver commands read this stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // stdout: outcome.stdout
            // ```
            stdout: outcome.stdout,
            // What: carries the captured standard error text.
            // Why:  Refusal sentences quote this stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // stderr: outcome.stderr
            // ```
            stderr: outcome.stderr,
        });
    }

    /// Make one disposable empty build context under the live base.
    ///
    /// What:
    ///     creates the base folder recursively and then a temporary folder with the given prefix;
    ///     its sibling returning a bare path would leave the folder behind after use.
    /// Why:
    ///     `BuildContext` owns the temporary directory and removes it on success or failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async createBuildContext(prefix) {
    ///   await mkdir(base, { recursive: true });
    ///   return await mkdtempDisposable(join(base, prefix));
    /// }
    /// ```
    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        // What: `created` is the result of making the base folder recursively.
        // Why:  `mkdtemp` needs its parent directory to exist first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await mkdir(base, { recursive: true });
        // ```
        if let Err(error) = fs::create_dir_all(self.context_base.as_path()) {
            // What: returns a verification error naming the base folder that failed.
            // Why:  No context can be made below a folder the process cannot create.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(`could not create ${base}: ${error}`);
            // ```
            return Err(NativeVerificationError::new(format!(
                "could not create the build context base {}: {error}",
                self.context_base.display()
            )));
        }
        // What: `directory` is the temporary directory result for the prefixed folder.
        // Why:  `BuildContext` will own it and remove it when dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = await mkdtempDisposable(join(base, prefix));
        // ```
        let directory = match tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(self.context_base.as_path())
        {
            Ok(created) => created,
            Err(error) => {
                // What: returns a verification error naming the scratch base.
                // Why:  A failed context creation must not look like a build result.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new NativeVerificationError(`could not create a build context under ${base}: ${error}`);
                // ```
                return Err(NativeVerificationError::new(format!(
                    "could not create a build context under {}: {error}",
                    self.context_base.display()
                )));
            }
        };
        // What: wraps the temporary directory in the layer's build context record.
        // Why:  Callers lend its path to a build command and drop it at scope end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return directory;
        // ```
        return Ok(BuildContext::new(directory));
    }
}

/// Select tests through the shared mutation engine's canonical helper.
impl TestSelectionArguments for LiveBase {
    /// Insert the nextest filterset into one campaign command.
    ///
    /// What:
    ///     delegates to the shared `mutation_plan_campaign_pass_commands::select_tests_arguments`;
    ///     its sibling local copy would duplicate trimming and error behavior.
    /// Why:
    ///     pass one keeps the shared engine's exact command insertion and refusals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// selectTestsArguments({ command, filterset })
    /// ```
    fn select_tests_arguments(
        &self,
        command: &[String],
        filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        // What: returns the canonical helper's answer or refusal unchanged.
        // Why:  The shared engine owns the one selection grammar.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return selectTestsArguments({ command, filterset });
        // ```
        return canonical_select_tests_arguments(command, filterset);
    }
}

/// Run gate commands through the shared supervisor's default layer.
impl GateCommandLayer for LiveBase {
    /// Run one gate command and keep the TypeScript outcome shape.
    ///
    /// What:
    ///     calls `DefaultGateCommandLayer` and fills the problem sentence for a signal-ended child;
    ///     its sibling returning the default directly would lose the signal outcome `execFile` reports.
    /// Why:
    ///     gate refusals must distinguish a signaled child from a timeout and a failed start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async run(request) { return await runGateCommand(request); }
    /// ```
    fn run(
        &self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome {
        // What: `default_layer` is the shared supervisor's gate command layer.
        // Why:  One start, capture and deadline path serves production runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const defaultLayer = DefaultGateCommandLayer;
        // ```
        let default_layer = DefaultGateCommandLayer;
        // What: `outcome` is the supervisor's answer for this request.
        // Why:  Its status, streams, timeout and problem fields are the layer result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = defaultLayer.run(request);
        // ```
        let outcome: GateCommandOutcome = default_layer.run(request);
        // What: checks whether the child ended by a signal rather than an exit code.
        // Why:  `execFile` reports a signal-ended child as a failed run with a problem sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (outcome.status === -1 && !outcome.timedOut && outcome.problem === undefined) { ... }
        // ```
        if outcome.status == -1 && !outcome.timed_out && outcome.problem.is_none() {
            // What: `command_line` joins the program and every argument with one space.
            // Why:  Node's `execFile` failure sentence names the command that way.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const commandLine = [request.program, ...request.args].join(' ');
            // ```
            let mut command_line: String = String::from(request.program);
            // What: visits each argument word in order.
            // Why:  The sentence keeps the complete argument array.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const argument of request.args) { ... }
            // ```
            for argument in request.args {
                // What: appends one separating space before the word.
                // Why:  The words stay distinguishable in the sentence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // commandLine += ' ';
                // ```
                command_line.push(' ');
                // What: appends the argument text itself.
                // Why:  The failure sentence quotes the command that was started.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // commandLine += argument;
                // ```
                command_line.push_str(argument.as_str());
            }
            // What: returns the outcome with Node's signaled-command problem sentence.
            // Why:  Callers see the same problem text and refusal sentence as TypeScript.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { ...outcome, problem: `Command failed: ${commandLine}\n` };
            // ```
            return GateCommandOutcome {
                // What: keeps the shared supervisor's status of minus one.
                // Why:  No exit code was reported for a signaled child.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // status: -1
                // ```
                status: outcome.status,
                // What: keeps captured standard output text.
                // Why:  A caller may quote output printed before the signal.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // stdout: outcome.stdout
                // ```
                stdout: outcome.stdout,
                // What: keeps captured standard error text.
                // Why:  A caller may quote output printed before the signal.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // stderr: outcome.stderr
                // ```
                stderr: outcome.stderr,
                // What: keeps the false timeout marker.
                // Why:  A signal-ended child did not reach the deadline.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // timedOut: false
                // ```
                timed_out: outcome.timed_out,
                // What: carries the `execFile`-shaped problem sentence.
                // Why:  The or-throw formatter names the step and this problem.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // problem: `Command failed: ${commandLine}\n`
                // ```
                problem: Some(format!("Command failed: {command_line}\n")),
            };
        }
        // What: returns the supervisor's outcome unchanged for every other ending.
        // Why:  Success, nonzero, missing program and timeout already match TypeScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return outcome;
        // ```
        return outcome;
    }
}
