//! What:
//!  Controls for the launcher flow with inert no-op stand-ins.
//! Why:
//!  The flow must print image lines before making directories,
//!  create both directories before starting units,
//!  and stop on missing images or directory failures without starting units.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // main() with stand-in ensureUnitImages, mkdir and launchUnits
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
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_error::LauncherRunError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_run::{
    LauncherRunEffects,
    run_launcher,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::CapturedResult;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::LauncherFailure;
use scripted_command_runner::ScriptedCommandRunner;

/// What:
///  Run the launcher flow with an inert runner,
///  recording starter,
///  recording directory callback and recording line printer.
/// Why:
///  The inert stand-ins test the complete ordering without starting host programs.
#[tokio::test]
async fn inert_stand_ins_run_the_launcher_flow_in_order() {
    // What: Build the argument and environment inputs.
    // Why: One valid launch needs one file and image tag inspection.
    let argv: Vec<String> = launcher_argv(&[], "w", &["a.rs"]);
    let environment = launcher_environment(&[]);
    let input = flow_input(argv.as_slice(), &environment);
    // What: Script one successful Podman inspection response.
    // Why: The image check reads a full image ID before the launch continues.
    let mut runner = ScriptedCommandRunner {
        calls: Vec::new(),
        responses: vec![inspected_image()],
        start_failure: None,
    };
    // What: Create the recording starter that accepts the unit.
    // Why: Launching needs one outcome per planned unit.
    let starter = RecordingStarter {
        calls: RefCell::new(Vec::new()),
        fail: false,
    };
    // What: Record every effect in one ordered event list.
    // Why: The event order proves image printing, then directories, then launch printing.
    let events = RefCell::new(Vec::<String>::new());
    let mut create_directory = |path: &str| -> Result<(), LauncherRunError> {
        events.borrow_mut().push(format!("dir:{path}"));
        return Ok(());
    };
    let mut print_line = |line: &str| {
        events.borrow_mut().push(format!("print:{line}"));
    };
    // What: Build the effect record with the inert stand-ins.
    // Why: The flow has one implementation for tests and production.
    let mut effects: LauncherRunEffects<'_> = LauncherRunEffects {
        runner: &mut runner,
        starter: &starter,
        create_directory: &mut create_directory,
        print_line: &mut print_line,
    };
    // What: Run the launcher flow.
    // Why: The status and every recorded effect are checked below.
    let status: i32 = run_launcher(&input, &mut effects)
        .await
        .expect("inert launch succeeds");
    assert_eq!(status, 0);
    // What: Compare the ordered effect list with the expected flow.
    // Why: Image lines print before mkdir and launch lines print after both directories exist.
    assert_eq!(
        events.borrow().as_slice(),
        [
            String::from("print:Image tags: all 1 unit tags in localhost/product-test exist."),
            String::from("dir:/logs"),
            String::from("dir:/tmp-dir"),
            String::from("print:mutpar-w-a: started"),
            String::from("print:wait with: systemctl --user is-active mutpar-w-a"),
        ]
    );
    // What: Check the single Podman inspection call and its replacement environment.
    // Why: The runner gets one inspect call and no host probe entry.
    assert_eq!(runner.calls.len(), 1);
    let call = &runner.calls[0];
    assert_eq!(call.program.as_str(), "podman");
    assert_eq!(
        call.args,
        [
            String::from("image"),
            String::from("inspect"),
            String::from("localhost/product-test:w0"),
            String::from("--format"),
            String::from("{{.Id}}"),
        ]
    );
    let inspection = call.environment.as_ref().expect("inspection environment");
    assert_eq!(inspection.get("IMG_TAG").map(String::as_str), Some("w0"));
    assert_eq!(
        inspection.get("TMPDIR").map(String::as_str),
        Some("/tmp-dir")
    );
    assert_eq!(inspection.get("HOME").map(String::as_str), Some("/h"));
    assert!(!inspection.contains_key("MUTATION_LAUNCHER_PROBE"));
    // What: Check the single unit start call and its planned arguments.
    // Why: The starter receives the unit name and full systemd-run argument list.
    let started = starter.calls.borrow();
    assert_eq!(started.len(), 1);
    assert_eq!(started[0].unit.as_str(), "mutpar-w-a");
    assert!(
        started[0]
            .systemd_run_arguments
            .iter()
            .any(|argument| return argument == "--unit=mutpar-w-a")
    );
    assert!(
        started[0]
            .systemd_run_arguments
            .iter()
            .any(|argument| return argument == "--setenv=IMG_TAG=w0")
    );
}

/// What:
///  A missing image refusal is tooling advice and stops before directories or starts.
/// Why:
///  The launcher must print only the refusal message and create no directories.
#[tokio::test]
async fn missing_image_tooling_error_stops_before_directories_and_starter() {
    // What: Build one valid launch input.
    // Why: Image preparation is the first effect after planning.
    let argv: Vec<String> = launcher_argv(&[], "w", &["a.rs"]);
    let environment = launcher_environment(&[]);
    let input = flow_input(argv.as_slice(), &environment);
    // What: Script a missing-image Podman answer.
    // Why: The refusal must name every missing tag and stop the launch.
    let mut runner = ScriptedCommandRunner {
        calls: Vec::new(),
        responses: vec![CapturedResult {
            status: 125,
            signal: String::new(),
            stdout: String::new(),
            stderr: String::from("Error: localhost/product-test:w0: image not known\n"),
        }],
        start_failure: None,
    };
    let starter = RecordingStarter {
        calls: RefCell::new(Vec::new()),
        fail: false,
    };
    let events = RefCell::new(Vec::<String>::new());
    let mut create_directory = |path: &str| -> Result<(), LauncherRunError> {
        events.borrow_mut().push(format!("dir:{path}"));
        return Ok(());
    };
    let mut print_line = |line: &str| {
        events.borrow_mut().push(format!("print:{line}"));
    };
    let mut effects: LauncherRunEffects<'_> = LauncherRunEffects {
        runner: &mut runner,
        starter: &starter,
        create_directory: &mut create_directory,
        print_line: &mut print_line,
    };
    // What: Run the flow and expect its tooling refusal.
    // Why: A missing tag is operator-fixable advice with status one in the binary.
    let error: LauncherRunError = run_launcher(&input, &mut effects)
        .await
        .expect_err("missing image refuses the launch");
    assert_eq!(error.name(), "CargoMutantsToolingError");
    assert_eq!(error.tooling_message(), Some(error.message()));
    assert!(error.message().contains("localhost/product-test:w0"));
    assert!(events.borrow().is_empty());
    assert!(starter.calls.borrow().is_empty());
}

/// What:
///  A directory creation failure is unexpected and happens after image lines print.
/// Why:
///  The binary reports host failures with their Error class name and starts no unit.
#[tokio::test]
async fn directory_failure_is_unexpected_after_image_lines() {
    // What: Build one valid launch input.
    // Why: Image inspection succeeds before directory creation fails.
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
        fail: false,
    };
    let events = RefCell::new(Vec::<String>::new());
    let mut create_directory = |path: &str| -> Result<(), LauncherRunError> {
        events.borrow_mut().push(format!("dir:{path}"));
        // What: Return the same Node-style EEXIST error for the log directory.
        // Why: The flow must stop before creating the temporary directory or starting units.
        return Err(LauncherRunError::directory(SystemError::new(
            "EEXIST",
            "EEXIST: file already exists, mkdir '/logs'",
        )));
    };
    let mut print_line = |line: &str| {
        events.borrow_mut().push(format!("print:{line}"));
    };
    let mut effects: LauncherRunEffects<'_> = LauncherRunEffects {
        runner: &mut runner,
        starter: &starter,
        create_directory: &mut create_directory,
        print_line: &mut print_line,
    };
    // What: Run the flow and expect the unexpected directory failure.
    // Why: The error carries Error as its class and no tooling message.
    let error: LauncherRunError = run_launcher(&input, &mut effects)
        .await
        .expect_err("directory failure stops the launch");
    assert_eq!(error.name(), "Error");
    assert_eq!(
        error.message(),
        "EEXIST: file already exists, mkdir '/logs'"
    );
    assert!(error.tooling_message().is_none());
    assert_eq!(
        events.borrow().as_slice(),
        [
            String::from("print:Image tags: all 1 unit tags in localhost/product-test exist."),
            String::from("dir:/logs"),
        ]
    );
    assert!(starter.calls.borrow().is_empty());
}
