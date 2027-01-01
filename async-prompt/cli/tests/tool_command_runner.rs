#![cfg(unix)]

//! What:
//! Tests the child runner the tool-version readers use:
//! it finds a program on the snapshot's `PATH`,
//! passes only the snapshot's variables plus its additions,
//! captures output,
//! tells a failing status from a successful one,
//! and lets its caller end a running child.
//! Why:
//! A tool version must come from a child the worker can end,
//! and a child ended early must give no result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/tool_command_runner.test.ts
//! ```

use monochromatic_empty_home as _;

mod tool_version_fixtures;

/// Import the runner and its result under test.
/// What:
/// `CommandRun` holds what a child did,
/// and `ToolCommands` starts a child whose caller can end it.
/// Why:
/// Every test here checks one behavior of these two types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandRun, ToolCommands } from '../src/reading_the_tool_versions_of_rust_python_and_java/running_a_tool_command.ts';
/// ```
use async_prompt::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::{
    CommandRun,
    ToolCommands,
};

/// Import the hang limit every test of this repository waits under.
/// What:
/// `monochromatic_waiting_in_tests` is this repository's own library for tests that wait.
/// `A_HANG` is how long a test waits for something that has to come before it says that it never came.
/// Why:
/// The waits here are for real shells and processes,
/// and on a busy computer PowerShell alone took longer than the ten seconds these tests once gave it.
/// A test that passes never waits longer than it has to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_HANG } from '../../../waiting-in-tests/core-rust/src/lib.ts';
/// ```
use monochromatic_waiting_in_tests::A_HANG;

/// Import the shared fixtures.
/// What:
/// The fixture helpers make disposable folders,
/// stand-in programs and environment snapshots.
/// Why:
/// No test touches this machine's real tools,
/// home or temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch, ... } from './tool_version_fixtures/mod.ts';
/// ```
use crate::tool_version_fixtures::{
    DisposableFolder,
    answer_channel,
    machine_in,
    scratch,
    shell_quote,
    wait_for_answer,
    wait_for_file,
};

/// Import the borrowed path type.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The runner takes borrowed program and working-folder paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the atomic reference-counted pointer.
/// What:
/// `Arc` shares one owned value between this thread and a reader thread.
/// Its sibling `Rc` shares only within one thread.
/// Why:
/// The test ends the runner from the main thread while another thread runs a reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Both tasks close over the same object without any special wrapper.
/// ```
use std::sync::Arc;

/// Import the duration type.
/// What:
/// `Duration` is a length of time.
/// Why:
/// Every wait uses a deadline of this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMs = 10_000;
/// ```
use std::time::Duration;

/// The longest any test here waits for a child's marker or a reader's answer.
const WAIT_DEADLINE: Duration = A_HANG;

/// A program the fixture finds on the snapshot's `PATH` prints its arguments,
/// its working folder and selected variables.
#[test]
fn a_program_on_path_gets_its_arguments_folder_and_snapshot() {
    let fixture: DisposableFolder = scratch("runner-args-env");
    let bin: std::path::PathBuf = fixture.dir("bin");
    let work: std::path::PathBuf = fixture.dir("work");
    let log: std::path::PathBuf = fixture.path().join("run.log");
    let log_text: String = shell_quote(log.to_str().expect("fixture log path is UTF-8"));
    let body: String = format!(
        "printf '%s|%s|%s|%s|%s|%s' \"$PWD\" \"$1\" \"$2\" \"$MARKER\" \"${{RUSTUP_AUTO_INSTALL:-unset}}\" \"${{HOME:-unset}}\" > {log_text}\n"
    );
    fixture.write_program("bin/sample-tool", &body);
    let machine = fixture.machine_with_path(
        &bin,
        &[("MARKER", "snapshot-value"), ("RUSTUP_AUTO_INSTALL", "1")],
    );
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    let run: CommandRun = commands.run(
        Path::new("sample-tool"),
        &[
            String::from("first-argument"),
            String::from("second-argument"),
        ],
        &work,
        &[("RUSTUP_AUTO_INSTALL", "0")],
    );
    assert!(
        run.successful_text().is_some(),
        "run should finish successfully"
    );
    let observed: String = crate::tool_version_fixtures::read_file(&log);
    let expected_folder: String = work
        .canonicalize()
        .expect("canonical working folder")
        .to_str()
        .expect("working folder text")
        .to_owned();
    let observed_folder: String = observed.split('|').next().expect("first field").to_owned();
    assert_eq!(
        observed_folder, expected_folder,
        "the child runs in the working folder"
    );
    let fields: Vec<&str> = observed.split('|').collect();
    assert_eq!(fields.get(1), Some(&"first-argument"));
    assert_eq!(fields.get(2), Some(&"second-argument"));
    assert_eq!(fields.get(3), Some(&"snapshot-value"));
    assert_eq!(
        fields.get(4),
        Some(&"0"),
        "an addition overrides the snapshot"
    );
    assert_eq!(
        fields.get(5),
        Some(&"unset"),
        "the real HOME is not inherited"
    );
}

/// A missing program gives no result rather than starting anything.
#[test]
fn a_missing_program_gives_no_result() {
    let fixture: DisposableFolder = scratch("runner-missing");
    let bin: std::path::PathBuf = fixture.dir("bin");
    let work: std::path::PathBuf = fixture.dir("work");
    let machine = fixture.machine_with_path(&bin, &[]);
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    let run: CommandRun = commands.run(Path::new("does-not-exist"), &[], &work, &[]);
    assert_eq!(run, CommandRun::NoResult);
    assert!(run.successful_text().is_none());
}

/// A program that exits with a failing status reports that status and gives no successful text.
#[test]
fn a_failing_status_gives_no_successful_text() {
    let fixture: DisposableFolder = scratch("runner-failing");
    let bin: std::path::PathBuf = fixture.dir("bin");
    let work: std::path::PathBuf = fixture.dir("work");
    fixture.write_program(
        "bin/failing-tool",
        "printf 'out\\n'\nprintf 'err\\n' >&2\nexit 3\n",
    );
    let machine = fixture.machine_with_path(&bin, &[]);
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    let run: CommandRun = commands.run(Path::new("failing-tool"), &[], &work, &[]);
    match &run {
        CommandRun::Finished {
            success,
            stdout,
            stderr,
        } => {
            assert!(!*success);
            assert_eq!(stdout, b"out\n");
            assert_eq!(stderr, b"err\n");
        }
        CommandRun::NoResult => panic!("a child that exited has a finished status"),
    }
    assert!(run.successful_text().is_none());
}

/// Output that is not UTF-8 is not offered as successful text.
#[test]
fn non_utf8_output_gives_no_successful_text() {
    let fixture: DisposableFolder = scratch("runner-invalid-utf8");
    let bin: std::path::PathBuf = fixture.dir("bin");
    let work: std::path::PathBuf = fixture.dir("work");
    fixture.write_program("bin/raw-tool", "printf '\\377'\n");
    let machine = fixture.machine_with_path(&bin, &[]);
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    let run: CommandRun = commands.run(Path::new("raw-tool"), &[], &work, &[]);
    assert!(matches!(
        run,
        CommandRun::Finished {
            success: true,
            ..
        }
    ));
    assert!(run.successful_text().is_none());
}

/// A bare program name searches each `PATH` folder in order,
/// and a non-executable file there is not the program.
#[test]
fn path_entries_are_searched_in_order_and_only_executable_files_count() {
    let fixture: DisposableFolder = scratch("runner-path-order");
    let first_bin: std::path::PathBuf = fixture.dir("first-bin");
    let second_bin: std::path::PathBuf = fixture.dir("second-bin");
    let work: std::path::PathBuf = fixture.dir("work");
    // The first folder has a non-executable file with the program's name.
    fixture.write("first-bin/ordered-tool", "not a program\n");
    fixture.write_program("second-bin/ordered-tool", "printf 'second\\n'\n");
    let path_value: String = format!(
        "{}:{}",
        first_bin.to_str().expect("first bin path"),
        second_bin.to_str().expect("second bin path")
    );
    let machine = machine_in(fixture.path(), &[("PATH", &path_value)]);
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    let run: CommandRun = commands.run(Path::new("ordered-tool"), &[], &work, &[]);
    let text = run.successful_text().expect("the executable file is found");
    assert_eq!(text.stdout, "second\n");
}

/// A relative path with a folder part is resolved against the working folder.
#[test]
fn a_relative_program_path_resolves_against_the_working_folder() {
    let fixture: DisposableFolder = scratch("runner-relative-path");
    let work: std::path::PathBuf = fixture.dir("work");
    fixture.write_program("work/bin/tool", "printf 'relative\\n'\n");
    let machine = fixture.machine_with_path(fixture.path(), &[]);
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    let run: CommandRun = commands.run(Path::new("bin/tool"), &[], &work, &[]);
    let text = run.successful_text().expect("relative tool is started");
    assert_eq!(text.stdout, "relative\n");
}

/// Ending the runner kills a waiting child and gives no result,
/// and no later command starts.
#[test]
fn ending_the_runner_kills_its_child_and_refuses_later_starts() {
    let fixture: DisposableFolder = scratch("runner-end-all");
    let bin: std::path::PathBuf = fixture.dir("bin");
    let work: std::path::PathBuf = fixture.dir("work");
    let ready: std::path::PathBuf = fixture.path().join("ready");
    let later_marker: std::path::PathBuf = fixture.path().join("later");
    let ready_text: String = shell_quote(ready.to_str().expect("ready path is UTF-8"));
    let later_text: String = shell_quote(later_marker.to_str().expect("later path is UTF-8"));
    let slow_body: String =
        format!("printf 'early output\\n'\nprintf started > {ready_text}\nexec /bin/sleep 30\n");
    fixture.write_program("bin/slow-tool", &slow_body);
    let later_body: String = format!("printf ran > {later_text}\nprintf 'late\\n'\n");
    fixture.write_program("bin/late-tool", &later_body);
    let machine = fixture.machine_with_path(&bin, &[]);
    let commands: Arc<ToolCommands> = Arc::new(ToolCommands::from_machine(&machine));
    let (sender, receiver) = answer_channel::<CommandRun>();
    let thread_commands: Arc<ToolCommands> = Arc::clone(&commands);
    let thread_work: std::path::PathBuf = work.clone();
    let reader = std::thread::spawn(move || {
        let result: CommandRun =
            thread_commands.run(Path::new("slow-tool"), &[], &thread_work, &[]);
        sender.send(result).ok();
    });
    assert!(
        wait_for_file(&ready, WAIT_DEADLINE),
        "the slow child writes its marker before sleeping"
    );
    commands.end_all();
    let result: CommandRun = wait_for_answer(&receiver, WAIT_DEADLINE);
    assert_eq!(result, CommandRun::NoResult);
    reader.join().expect("reader thread ends");
    let refused: CommandRun = commands.run(Path::new("late-tool"), &[], &work, &[]);
    assert_eq!(refused, CommandRun::NoResult);
    assert!(
        !later_marker.exists(),
        "a command after end_all never starts"
    );
}
