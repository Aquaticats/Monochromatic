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

use std::cell::RefCell;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

use clap::Parser;

use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;

use crate::gate_checks_command::{
    GateCommandLayer,
    GateCommandOutcome,
    GateCommandRequest,
};
use crate::gate_checks_error::NativeVerificationError;
use crate::gate_checks_pair::{
    CaughtCheckValue,
    CommandOutcome,
    GateCheckRunLayers,
};
use crate::gate_checks_pass_one::TestSelectionArguments;
use crate::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
};
use crate::gate_checks_wrapper::CheckWrapperLayers;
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

impl GateCheckRunLayers for RecordingLayers {
    fn test_run<'a>(
        &'a self,
        deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<(), CaughtCheckValue>> + 'a>> {
        self.run_deadlines.borrow_mut().push(deadline_milliseconds);
        return Box::pin(async move {
            return Ok(());
        });
    }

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

impl GateCommandLayer for RecordingLayers {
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

impl TestSelectionArguments for RecordingLayers {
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

impl TestBaseLayers for RecordingLayers {
    fn run_command(
        &self,
        request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        self.base_commands.borrow_mut().push(request.args.clone());
        let stdout: String = if request.args.first().map(String::as_str) == Some("run") {
            String::from("control ok\n")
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
