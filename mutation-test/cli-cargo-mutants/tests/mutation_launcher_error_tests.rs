//! What:
//!  Controls for the launcher flow's parser,
//!  plan and host failure branches and its main error boundary.
//! Why:
//!  Tooling refusals print plain advice with status one while parser and host failures keep their class names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runLauncherMain({ main }) over CargoMutantsToolingError, TypeError and Error
//! ```

use monochromatic_empty_home as _;

#[path = "mutation_launcher_support/flow_standins.rs"]
mod flow_standins;
#[path = "mutation_units_support/scripted_command_runner.rs"]
mod scripted_command_runner;

use std::cell::RefCell;

use flow_standins::{
    RecordingStarter,
    flow_input,
    inspected_image,
    launcher_argv,
    launcher_environment,
};
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_errors::SystemError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptionsError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_directory::mkdir_failure;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_error::LauncherRunError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_run::{
    LauncherRunEffects,
    run_launcher,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::{
    LauncherFailure,
    MutationUnitsError,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_launcher_main::run_launcher_main;
use scripted_command_runner::ScriptedCommandRunner;

/// What:
///  Record one directory path and accept it.
/// Why:
///  The closure is passed into the shared flow effect record.
fn recording_directory(
    directories: &RefCell<Vec<String>>,
    path: &str,
) -> Result<(), LauncherRunError> {
    // What: Append the requested directory path.
    // Why: The test compares which directories were reached before a failure.
    directories.borrow_mut().push(String::from(path));
    return Ok(());
}

/// What:
///  A parser rejection stays an unexpected TypeError with no effects.
/// Why:
///  Only tooling refusals print plain advice while parser errors keep their class name.
#[tokio::test]
async fn parser_error_is_unexpected_type_error() {
    // What: Build an input with an unknown option.
    // Why: Clap rejects it before any pure planning or effect runs.
    let argv: Vec<String> = launcher_argv(&["--bogus", "x"], "w", &["a.rs"]);
    let environment = launcher_environment(&[]);
    let input = flow_input(argv.as_slice(), &environment);
    let mut runner = ScriptedCommandRunner {
        calls: Vec::new(),
        responses: Vec::new(),
        start_failure: None,
    };
    let starter = RecordingStarter {
        calls: RefCell::new(Vec::new()),
        fail: false,
    };
    let directories: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let mut create_directory = |path: &str| -> Result<(), LauncherRunError> {
        return recording_directory(&directories, path);
    };
    let mut print_line = |_line: &str| {};
    let mut effects: LauncherRunEffects<'_> = LauncherRunEffects {
        runner: &mut runner,
        starter: &starter,
        create_directory: &mut create_directory,
        print_line: &mut print_line,
    };
    // What: Run the flow and expect the parser branch.
    // Why: The parser rejection names TypeError and reports no tooling message.
    let error: LauncherRunError = run_launcher(&input, &mut effects)
        .await
        .expect_err("unknown option is rejected");
    assert_eq!(error.name(), "TypeError");
    assert!(!error.message().is_empty());
    assert!(error.tooling_message().is_none());
    assert!(directories.borrow().is_empty());
    assert!(runner.calls.is_empty());
    assert!(starter.calls.borrow().is_empty());
}

/// What:
///  A duplicate unit name is a tooling refusal before any effect.
/// Why:
///  The planner rejects two files deriving one unit name.
#[tokio::test]
async fn duplicate_unit_plan_is_tooling_error() {
    // What: Build a launch whose two files share one unit name.
    // Why: The duplicate refusal happens after parsing and before images or directories.
    let argv: Vec<String> = launcher_argv(&[], "w", &["a b.rs", "a-b.rs"]);
    let environment = launcher_environment(&[]);
    let input = flow_input(argv.as_slice(), &environment);
    let mut runner = ScriptedCommandRunner {
        calls: Vec::new(),
        responses: Vec::new(),
        start_failure: None,
    };
    let starter = RecordingStarter {
        calls: RefCell::new(Vec::new()),
        fail: false,
    };
    let directories: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let mut create_directory = |path: &str| -> Result<(), LauncherRunError> {
        return recording_directory(&directories, path);
    };
    let mut print_line = |_line: &str| {};
    let mut effects: LauncherRunEffects<'_> = LauncherRunEffects {
        runner: &mut runner,
        starter: &starter,
        create_directory: &mut create_directory,
        print_line: &mut print_line,
    };
    // What: Run the flow and expect a tooling refusal.
    // Why: Two files cannot share one systemd unit name.
    let error: LauncherRunError = run_launcher(&input, &mut effects)
        .await
        .expect_err("duplicate unit name is rejected");
    assert_eq!(error.name(), "CargoMutantsToolingError");
    assert!(error.tooling_message().is_some());
    assert!(error.message().contains("same unit name"));
    assert!(directories.borrow().is_empty());
    assert!(runner.calls.is_empty());
    assert!(starter.calls.borrow().is_empty());
}

/// What:
///  A starter failure propagates unchanged after both directories exist.
/// Why:
///  A failed program start is a host failure rather than tooling advice.
#[tokio::test]
async fn starter_failure_propagates_as_unexpected() {
    // What: Build one valid launch with a failing starter.
    // Why: Only the start failure path is under test.
    let argv: Vec<String> = launcher_argv(&[], "w", &["a.rs"]);
    let environment = launcher_environment(&[]);
    let input = flow_input(argv.as_slice(), &environment);
    let mut runner = ScriptedCommandRunner {
        calls: Vec::new(),
        responses: vec![inspected_image()],
        start_failure: None,
    };
    let starter = RecordingStarter {
        calls: RefCell::new(Vec::new()),
        fail: true,
    };
    let directories: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let mut create_directory = |path: &str| -> Result<(), LauncherRunError> {
        return recording_directory(&directories, path);
    };
    let mut print_line = |_line: &str| {};
    let mut effects: LauncherRunEffects<'_> = LauncherRunEffects {
        runner: &mut runner,
        starter: &starter,
        create_directory: &mut create_directory,
        print_line: &mut print_line,
    };
    // What: Run the flow and expect the starter error.
    // Why: The start error stays unexpected and the directories were already created.
    let error: LauncherRunError = run_launcher(&input, &mut effects)
        .await
        .expect_err("starter failure rejects the launch");
    assert_eq!(error.name(), "Error");
    assert_eq!(error.message(), "starter failed");
    assert!(error.tooling_message().is_none());
    assert_eq!(
        directories.borrow().as_slice(),
        [String::from("/logs"), String::from("/tmp-dir")]
    );
    assert_eq!(starter.calls.borrow().len(), 1);
}

/// What:
///  Directory failures render the captured Node-style EEXIST and ENOTDIR texts.
/// Why:
///  The unexpected stderr first line must match TypeScript's mkdir errors.
#[test]
fn mkdir_failure_matches_node_phrases() {
    // What: Build one already-existing and one not-a-directory operating system error.
    // Why: Both phrases came from the captured directory failure rows.
    let exists = std::io::Error::from_raw_os_error(17);
    let not_directory = std::io::Error::from_raw_os_error(20);
    let exists_failure: SystemError = mkdir_failure("/logs", &exists);
    assert_eq!(exists_failure.code.as_str(), "EEXIST");
    assert_eq!(
        exists_failure.message.as_str(),
        "EEXIST: file already exists, mkdir '/logs'"
    );
    let not_directory_failure: SystemError = mkdir_failure("/logs", &not_directory);
    assert_eq!(not_directory_failure.code.as_str(), "ENOTDIR");
    assert_eq!(
        not_directory_failure.message.as_str(),
        "ENOTDIR: not a directory, mkdir '/logs'"
    );
}

/// What:
///  The main boundary prints only tooling messages and returns one.
/// Why:
///  Parser and host failures propagate to the binary without becoming printed advice.
#[tokio::test]
async fn launcher_main_boundary_prints_only_tooling_messages() {
    // What: Collect reported messages through one shared callback.
    // Why: The callback is called at most once for a tooling refusal.
    let reported: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let mut report = |text: &str| {
        reported.borrow_mut().push(String::from(text));
    };
    // What: Run a tooling refusal through the main boundary.
    // Why: The message prints once and the returned status is one.
    let tooling_code = run_launcher_main(
        async {
            return Err(LauncherRunError::units(MutationUnitsError::tooling(
                "bad option",
            )));
        },
        &mut report,
    )
    .await
    .expect("tooling failure returns a status");
    assert_eq!(tooling_code, 1);
    assert_eq!(reported.borrow().as_slice(), [String::from("bad option")]);
    // What: Run a parser refusal through the same boundary.
    // Why: A TypeError propagates without reporting and keeps its class name.
    reported.borrow_mut().clear();
    let parser_error = run_launcher_main(
        async {
            return Err(LauncherRunError::options(LauncherOptionsError::Parser {
                message: String::from("clap says no"),
            }));
        },
        &mut report,
    )
    .await
    .expect_err("parser error propagates");
    assert_eq!(parser_error.name(), "TypeError");
    assert!(reported.borrow().is_empty());
}
