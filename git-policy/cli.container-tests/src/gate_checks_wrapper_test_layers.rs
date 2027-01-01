//! What:
//!  A recording layer record and parser helper shared by the wrapper controls.
//! Why:
//!  Dispatch controls assert the selected layer was called with the expected words,
//!  while no real check,
//!  command or container runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A CheckWrapperLayers record that records calls and returns fixed answers.
//! ```

/// Import the interior mutability cell the recording fields use.
///
/// What:
///  `RefCell` checks its borrow at run time and lets one owner change the value behind a shared reference;
///  its sibling `Mutex` also allows that but locks across threads.
/// Why:
///  `RecordingLayers` records every call inside `&self` trait methods,
///  which cannot take `&mut self`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records: string[][] = [];
/// ```
use std::cell::RefCell;
/// Import the future trait of the two check layers' answers.
///
/// What:
///  `Future` is the trait of a value that answers later;
///  its sibling `std::future::IntoFuture` is what an `await` accepts.
/// Why:
///  `GateCheckRunLayers` fixes both methods to answer a boxed future.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<void>;
/// ```
use std::future::Future;
/// Import the owned path type of the scratch base.
///
/// What:
///  `PathBuf` is an owned growable filesystem path;
///  its sibling `Path` is a borrowed view that cannot be stored in a record.
/// Why:
///  `RecordingLayers` keeps the folder its build contexts are made under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratchBase: string;
/// ```
use std::path::PathBuf;
/// Import the pinned reference type of a boxed future.
///
/// What:
///  `Pin` guarantees a value stays at one address while a reference to it exists;
///  its sibling `Box` may move its contents freely.
/// Why:
///  the two check layer methods answer `Pin<Box<dyn Future<...>>>`,
///  which is how this codebase holds a future of unknown type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no move semantics; addresses are stable
/// ```
use std::pin::Pin;

/// Import clap's option parsing derive.
///
/// What:
///  `Parser` derives the argument reader from a struct's fields and adds `try_parse_from`;
///  its sibling `Command` builds a parser by hand.
/// Why:
///  `parse` reads one argument array into the wrapper's `CheckWrapperCli`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::Parser;

/// Import the tooling error type a selection refusal answers with.
///
/// What:
///  `CargoMutantsToolingError` is the mutation engine's one tooling refusal,
///  carrying the sentence a refused flag or selection reports;
///  its sibling `NativeVerificationError` is the gate's own refusal class.
/// Why:
///  `select_tests_arguments` answers this type when a filterset is refused,
///  and the recording layer always accepts one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CargoMutantsToolingError extends Error {}
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;

/// Import the command layer trait,
/// its request and its outcome.
///
/// What:
///     `GateCommandLayer` is the one-method trait that runs a gate command,
///     `GateCommandRequest` is one request (program,
///     arguments,
///     folders),
///     and `GateCommandOutcome` is its streams and status;
///     their sibling is the real bounded command runner.
/// Why:
///     `RecordingLayers` implements it so a dispatch control sees the systemd-run arguments
///     and its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateCommandLayer } from './gate-checks-command.ts';
/// ```
use crate::gate_checks_command::{
    GateCommandLayer,
    GateCommandOutcome,
    GateCommandRequest,
};
/// Import the verification refusal type.
///
/// What:
///  `NativeVerificationError` is one refusal with its class name and sentence;
///  its sibling `CargoMutantsToolingError` above is the mutation engine's.
/// Why:
///  the test base layer methods answer it when a base command or context creation is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use crate::gate_checks_error::NativeVerificationError;
/// Import the pair layer trait and its types.
///
/// What:
///     `CaughtCheckValue` is the caught reason a throwing check answers,
///     `CommandOutcome` is one command's streams and status,
///     and `GateCheckRunLayers` is the two-method layer the pair runner awaits;
///     their siblings are the pair runner and its options.
/// Why:
///     `RecordingLayers` implements this trait so the dispatch control can see which bounds were passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateCheckRunLayers } from './gate-checks-pair.ts';
/// ```
use crate::gate_checks_pair::{
    CaughtCheckValue,
    CommandOutcome,
    GateCheckRunLayers,
};
/// Import the selection adapter trait the pass-one step reads.
///
/// What:
///  `TestSelectionArguments` is the trait that turns a command word list and a filterset
///  into the argument array that selects those tests;
///  its sibling the production adapter builds the real cargo nextest words.
/// Why:
///  `RecordingLayers` implements it to record each filterset the pass-one step selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestSelectionArguments = { selectTestsArguments(command: string[], filterset: string): string[] };
/// ```
use crate::gate_checks_pass_one::TestSelectionArguments;
/// Import the test base layer trait and its types.
///
/// What:
///     `BuildContext` is one disposable folder a Containerfile is written into,
///     `TestBaseCommandOutcome` is a base command's streams and status,
///     `TestBaseCommandRequest` is one base command request,
///     and `TestBaseLayers` is the trait that runs base commands and creates contexts;
///     their siblings are the download control and the image helpers that call them.
/// Why:
///     `RecordingLayers` implements this trait so a wrapper control can see the base image commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TestBaseLayers } from './gate-checks-test-base-layers.ts';
/// ```
use crate::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
};
/// Import the wrapper's layer record trait.
///
/// What:
///  `CheckWrapperLayers` is the trait that joins the command,
///  check,
///  selection and test base layers into the one record the wrapper dispatch takes;
///  its sibling `UnboundLayers` refuses every operation instead.
/// Why:
///  `RecordingLayers` implements it with no overrides,
///  because the other four implementations already give it every method the wrapper needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layers: CheckWrapperLayers = { ... };
/// ```
use crate::gate_checks_wrapper::CheckWrapperLayers;
/// Import the wrapper's parsed command line type.
///
/// What:
///  `CheckWrapperCli` is clap's parsed form of the wrapper's command line:
///  the selected subcommand and its options;
///  its sibling `CheckWrapperCommand` names the subcommands alone.
/// Why:
///  `parse` answers one from an argument array so a dispatch control can hand it to the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckWrapperCli } from './gate-checks-wrapper-cli.ts';
/// ```
use crate::gate_checks_wrapper_cli::CheckWrapperCli;

/// A layer record that records each call and returns fixed answers.
pub(crate) struct RecordingLayers {
    /// Base directory for build contexts.
    pub scratch_base: PathBuf,
    /// Deadlines each run layer received.
    pub run_deadlines: RefCell<Vec<u64>>,
    /// Argument arrays each command layer call received.
    pub command_args: RefCell<Vec<Vec<String>>>,
    /// Filtersets each selection call received.
    pub selections: RefCell<Vec<String>>,
    /// Argument arrays each test base command received.
    pub base_commands: RefCell<Vec<Vec<String>>>,
}

/// What:
///  `impl RecordingLayers` builds the recording layer with every record empty and one scratch base.
/// Why:
///  each dispatch control starts from empty records and reads them after the call it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layers = { scratchBase, runDeadlines: [], commandArgs: [], selections: [], baseCommands: [] };
/// ```
impl RecordingLayers {
    /// Build a recording layer under one scratch base.
    pub(crate) fn new(scratch_base: PathBuf) -> Self {
        return Self {
            scratch_base,
            run_deadlines: RefCell::new(Vec::new()),
            command_args: RefCell::new(Vec::new()),
            selections: RefCell::new(Vec::new()),
            base_commands: RefCell::new(Vec::new()),
        };
    }
}

/// What:
///  `impl GateCheckRunLayers for RecordingLayers` records each bound it is handed and answers an immediate pass
///  for the suite run and a zero-status outcome for Clippy.
/// Why:
///  the dispatch controls assert which layer was called with which deadline without running a suite or Clippy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runLayers: GateCheckRunLayers = { testRun, clippyRun };
/// ```
impl GateCheckRunLayers for RecordingLayers {
    /// What:
    ///  record `deadline_milliseconds` in `run_deadlines` and answer a future that settles successfully.
    /// Why:
    ///  the dispatch control compares the bound the pair runner passed with the one the CLI stated.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// testRun(deadlineMilliseconds) { runDeadlines.push(deadlineMilliseconds); return Promise.resolve(); }
    /// ```
    fn test_run<'a>(
        &'a self,
        deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<(), CaughtCheckValue>> + 'a>> {
        self.run_deadlines.borrow_mut().push(deadline_milliseconds);
        return Box::pin(async move {
            return Ok(());
        });
    }

    /// What:
    ///  record `deadline_milliseconds` in `run_deadlines` and answer a future settling with a zero-status,
    ///  empty-stream outcome.
    /// Why:
    ///  the Clippy layer's answer is a command outcome,
    ///  and the dispatch control only compares the bound and the printed verdict.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clippyRun(deadlineMilliseconds) { runDeadlines.push(deadlineMilliseconds); return Promise.resolve({ status: 0, stdout: '', stderr: '' }); }
    /// ```
    fn clippy_run<'a>(
        &'a self,
        deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<CommandOutcome, CaughtCheckValue>> + 'a>> {
        self.run_deadlines.borrow_mut().push(deadline_milliseconds);
        return Box::pin(async move {
            return Ok(CommandOutcome {
                status: Some(0),
                stdout: String::new(),
                stderr: String::new(),
            });
        });
    }
}

/// What:
///  `impl GateCommandLayer for RecordingLayers` records each argument array it is handed
///  and answers a queued,
///  timed-out-free,
///  problem-free status-zero outcome with `queued\n` on standard output.
/// Why:
///  the dispatch control compares the exact systemd-run words and the line the wrapper prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run(request) { commandArgs.push(request.args); return { status: 0, stdout: 'queued\n', stderr: '' }; }
/// ```
impl GateCommandLayer for RecordingLayers {
    /// What:
    ///  append `request.args` to `command_args` and answer the fixed `queued` outcome.
    /// Why:
    ///  the start-checks controls read the argument arrays the start step sent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(request) { commandArgs.push(request.args); return ...; }
    /// ```
    fn run(
        &self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome {
        self.command_args.borrow_mut().push(request.args.to_vec());
        return GateCommandOutcome {
            status: 0,
            stdout: String::from("queued\n"),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        };
    }
}

/// What:
///  `impl TestSelectionArguments for RecordingLayers` records each filterset and appends it to the command as `--filterset=<name>`.
/// Why:
///  the dispatch control compares the filterset the pass-one step passed with the one the CLI stated,
///  and the appended word stands in for what a real selection would produce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// selectTestsArguments(command, filterset) { selections.push(filterset); return [...command, `--filterset=${filterset}`]; }
/// ```
impl TestSelectionArguments for RecordingLayers {
    /// What:
    ///  record `filterset` in `selections` and answer a copy of `command` with `--filterset=<name>` appended.
    /// Why:
    ///  the control sees both what was asked for and what the next command would receive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// selectTestsArguments(command, filterset) { ... }
    /// ```
    fn select_tests_arguments(
        &self,
        command: &[String],
        filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        self.selections.borrow_mut().push(String::from(filterset));
        let mut selected: Vec<String> = command.to_vec();
        selected.push(format!("--filterset={filterset}"));
        return Ok(selected);
    }
}

/// What:
///  `impl TestBaseLayers for RecordingLayers` records each base image command and answers a zero-status outcome,
///  whose standard output is `control ok\n` for a `run` call,
///  and makes each build context under its scratch base.
/// Why:
///  the dispatch control compares the base image commands the wrapper sent
///  and reads the control's line without touching a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseLayers: TestBaseLayers = { runCommand, createBuildContext };
/// ```
impl TestBaseLayers for RecordingLayers {
    /// What:
    ///  record `request.args` in `base_commands` and answer a zero-status outcome whose
    ///  standard output is `control ok\n` when the first argument is `run`.
    /// Why:
    ///  the download control parses that line,
    ///  and the wrapper control compares what the base helpers invoked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runCommand(request) { baseCommands.push(request.args); return { status: 0, stdout: request.args[0] === 'run' ? 'control ok\n' : '' }; }
    /// ```
    fn run_command(
        &self,
        request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        self.base_commands.borrow_mut().push(request.args.clone());
        // What: `stdout` holds `control ok\n` for the download control run, the wrapper writer's two names for its call, and nothing else.
        // Why:  the base helpers parse each program's own answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stdout = request.args[0] === 'run' ? 'control ok\n' : request.program === 'node' && request.args[0]?.endsWith('pacman-mirror-retry-wrapper.ts') ? 'pacman\n/usr/local/bin/pacman\n' : '';
        // ```
        let stdout: String = if request.args.first().map(String::as_str) == Some("run") {
            String::from("control ok\n")
        } else if request.program == "node"
            && request
                .args
                .first()
                .is_some_and(|argument| return argument.ends_with("pacman-mirror-retry-wrapper.ts"))
        {
            String::from("pacman\n/usr/local/bin/pacman\n")
        } else {
            String::new()
        };
        return Ok(TestBaseCommandOutcome {
            status: Some(0),
            signal: None,
            stdout,
            stderr: String::new(),
        });
    }

    /// What:
    ///  make one temporary folder named with `prefix` under `scratch_base` and answer it as a `BuildContext`.
    /// Why:
    ///  the base helpers need a real folder to write a Containerfile into,
    ///  and the fixture's own scratch base keeps that folder disposable.
    /// Panics when the folder cannot be made under the scratch base.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mkdtempSync(join(scratchBase, prefix));
    /// ```
    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        let directory = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(self.scratch_base.as_path())
            .expect("build context is made");
        return Ok(BuildContext::new(directory));
    }
}

/// The recording layers use the scripted default pair operation.
impl CheckWrapperLayers for RecordingLayers {}

/// Parse one command line array with clap.
pub(crate) fn parse(arguments: &[&str]) -> CheckWrapperCli {
    return CheckWrapperCli::try_parse_from(arguments).expect("arguments parse");
}
