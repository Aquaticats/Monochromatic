#![cfg(unix)]

//! What:
//! Runs the real prompt worker over the seven code-backed tool-version segments:
//! `rust`,
//! `python`,
//! `c`,
//! `java`,
//! `gradle`,
//! `terraform` and `package`.
//! Why:
//! The worker must give each switched-on entry its value through its code instead of a `run` list,
//! write no result for a switched-off entry,
//! and end every child its readers start when the shell closes the liveness pipe.

use monochromatic_empty_home as _;

mod code_backed_tool_version_worker_fixtures;
mod worker_fixtures;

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

/// Import the sorted results map.
/// What:
/// `BTreeMap` owns its keys and keeps them sorted;
/// its siblings `HashMap` has no order and `Vec<(K, V)>` allows repeated keys.
/// Why:
/// `read_results` returns each segment's result mapped by segment name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const results = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Tests keep result-folder paths and hand borrowed folders to helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the thread sleep function.
/// What:
/// `thread::sleep` pauses the test thread for a span of time.
/// Why:
/// The off test waits briefly for any wrongly started segment to show its result before checking none exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: await new Promise((resolve) => setTimeout(resolve, ms));
/// ```
use std::thread;

/// Import the time span type.
/// What:
/// `Duration` is a length of time held as seconds and nanoseconds.
/// Its siblings are `Instant`,
/// a point on the monotonic clock,
/// and `SystemTime`,
/// a point on the wall clock.
/// Why:
/// Every wait has a deadline and the off test has a short settle pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: durations are milliseconds in TS.
/// ```
use std::time::Duration;

/// Import the results reader.
/// What:
/// `read_results` reads every result present in a prompt's results folder into a map by segment name.
/// Why:
/// Tests inspect which segments wrote results and what text each holds while the hold segment keeps the worker alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readResults } from '../src/keeping_results_for_a_prompt/reading_writing_and_removing_results.ts';
/// ```
use async_prompt::keeping_results_for_a_prompt::reading_writing_and_removing_results::read_results;

/// Import the worker fixture helpers.
/// What:
/// `WorkerScratch` makes disposable folders and a real bash session;
/// `wait_for`,
/// `wait_for_marker` and `processes_in_group` bound waits and observe processes.
/// Why:
/// Every test runs the worker through a real shell holding the liveness pipe and uses disposable folders only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkerScratch, processesInGroup, waitFor, waitForMarker } from './worker_fixtures/mod.ts';
/// ```
use crate::worker_fixtures::{
    WorkerScratch,
    processes_in_group,
    wait_for,
    wait_for_marker,
};

/// Import this piece's fixture helpers.
/// What:
/// The helpers write one segment's inputs and stand-ins,
/// the hold and unused-`run` stand-ins,
/// the test configuration,
/// and parse process markers.
/// Why:
/// All seven segments share the same worker test shape but need their own inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './code_backed_tool_version_worker_fixtures/mod.ts';
/// ```
use crate::code_backed_tool_version_worker_fixtures::{
    expected_segment_value,
    parse_child_and_group,
    parse_process_and_group,
    prepare_hold,
    prepare_segment_inputs,
    prepare_slow_child_stand_in,
    set_marker_variable,
    write_package_default_configuration,
    write_run_blocker_stand_in,
    write_switch_marker,
    write_switched_configuration,
};

/// The seven code-backed segment names the design names.
/// Why:
/// On and off tests run over the same complete list.
const CODE_BACKED_SEGMENTS: [&str; 7] = [
    "rust",
    "python",
    "c",
    "java",
    "gradle",
    "terraform",
    "package",
];

/// The five code-backed segments whose code starts a child command.
/// Why:
/// Gradle and Terraform run no command by design,
/// while these five start a tool or package command.
const CHILD_STARTING_SEGMENTS: [&str; 5] = ["rust", "python", "c", "java", "package"];

/// The deadline every wait in these tests uses.
/// Why:
/// No wait may hang forever when a worker or result never arrives.
const WAIT_LIMIT: Duration = A_HANG;

/// The pause an off test gives a wrongly started segment to write its result.
/// Why:
/// The target segment is not started when off,
/// so a brief settle makes a buggy start visible before checking absence.
const SETTLE_WAIT: Duration = Duration::from_millis(300);

/// The environment variable the Terraform command marker path is passed in.
const TERRAFORM_MARKER_VARIABLE: &str = "ASYNC_PROMPT_TEST_TERRAFORM_MARKER";

/// What:
/// Says whether a process number still names a live process.
/// Why:
/// Child-ending tests check both the tool process and its child are gone after the pipe closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processExists(pid: number): boolean {
///   return existsSync(`/proc/${pid}`);
/// }
/// ```
fn process_exists(pid: i32) -> bool {
    // `Path::new` borrows the built `/proc` path and `.exists()` checks for it.
    let path_text: String = format!("/proc/{pid}");
    return Path::new(&path_text).exists();
}

/// Every code-backed segment writes its code's value when its entry is switched on.
#[test]
fn each_code_backed_segment_writes_its_value_when_switched_on() {
    // `for segment_name in CODE_BACKED_SEGMENTS` takes each segment name in turn.
    for segment_name in CODE_BACKED_SEGMENTS {
        // `format!` gives each fixture its own name so parallel tests and reruns cannot collide.
        let fixture_name: String = format!("code-{segment_name}-on");
        // `WorkerScratch::new` makes the disposable folders and environment.
        let mut scratch = WorkerScratch::new(&fixture_name);
        // `scratch.dir` makes the working folder the prompt shows.
        let folder: PathBuf = scratch.dir("project");
        // `write_switch_marker` writes the file that switches this segment on.
        write_switch_marker(&scratch, &folder, segment_name);
        // `prepare_segment_inputs` writes the stand-in commands and files this reader needs.
        prepare_segment_inputs(&mut scratch, &folder, segment_name);
        // `write_run_blocker_stand_in` writes a stand-in that records if a `run` list wrongly starts.
        let run_marker: PathBuf = write_run_blocker_stand_in(&mut scratch);
        // `prepare_hold` writes the slow segment that keeps the worker alive while the result is read.
        let hold_marker: PathBuf = prepare_hold(&mut scratch, &folder);
        // `write_switched_configuration` gives the segment its switch and a bogus `run` list.
        write_switched_configuration(&scratch, segment_name, true);
        // `start_in_bash` starts real bash holding the liveness pipe until the test closes its input.
        let mut shell = scratch.start_in_bash(&folder, "hold", Some(&hold_marker));
        // `.to_path_buf()` copies the printed results folder path into an owned path.
        let results_folder: PathBuf = shell.results_folder().to_path_buf();
        // `wait_for_marker` reads the hold stand-in's process number and group.
        let hold_text: String = wait_for_marker(&hold_marker);
        let (_hold_pid, group): (i32, i32) = parse_process_and_group(&hold_text);
        // `expected_segment_value` builds the exact value the reader code should write.
        let expected: String = expected_segment_value(segment_name);
        // `wait_for` waits until this segment's result appears in the results folder.
        let result_label: String = format!("{segment_name} result in the results folder");
        wait_for(&result_label, WAIT_LIMIT, || {
            // `read_results(&results_folder)` borrows the folder path and reads its result files.
            let results: BTreeMap<String, String> = read_results(&results_folder);
            // `.get(segment_name).map(String::as_str)` borrows the result text for comparison.
            return results.get(segment_name).map(String::as_str) == Some(expected.as_str());
        });
        // `read_results` reads the results after the waited condition holds.
        let results: BTreeMap<String, String> = read_results(&results_folder);
        assert_eq!(
            results.get(segment_name).map(String::as_str),
            Some(expected.as_str()),
            "segment {segment_name} writes its code's value"
        );
        // `!run_marker.exists()` checks the bogus `run` list never started a child.
        assert!(
            !run_marker.exists(),
            "segment {segment_name} ignores a configured run list"
        );
        // `close_input` closes the test's end of bash's input pipe, so bash closes the liveness pipe.
        shell.close_input();
        // `wait_for` waits for the whole worker group to disappear.
        let close_label: String = format!("{segment_name} worker group ended after pipe close");
        wait_for(&close_label, WAIT_LIMIT, || {
            return processes_in_group(group).is_empty();
        });
        // `wait` reaps bash and returns its status.
        let status = shell.wait();
        assert!(status.success(), "bash fixture ended cleanly: {status}");
    }
}

/// Every code-backed segment writes no result when its entry is switched off.
#[test]
fn each_code_backed_segment_writes_no_result_when_switched_off() {
    // `for segment_name in CODE_BACKED_SEGMENTS` takes each segment name in turn.
    for segment_name in CODE_BACKED_SEGMENTS {
        // `format!` gives each fixture its own name.
        let fixture_name: String = format!("code-{segment_name}-off");
        // `WorkerScratch::new` makes the disposable folders and environment.
        let mut scratch = WorkerScratch::new(&fixture_name);
        // `scratch.dir` makes the working folder the prompt shows.
        let folder: PathBuf = scratch.dir("project");
        // `prepare_segment_inputs` still writes the reader's inputs, so only the switch turns it off.
        prepare_segment_inputs(&mut scratch, &folder, segment_name);
        // `write_run_blocker_stand_in` writes the unused-`run` marker stand-in.
        let run_marker: PathBuf = write_run_blocker_stand_in(&mut scratch);
        // `prepare_hold` writes the slow segment that keeps the worker alive.
        let hold_marker: PathBuf = prepare_hold(&mut scratch, &folder);
        // `write_switched_configuration` names a switch marker the test does not write.
        write_switched_configuration(&scratch, segment_name, true);
        // `start_in_bash` starts real bash holding the liveness pipe.
        let mut shell = scratch.start_in_bash(&folder, "hold", Some(&hold_marker));
        // `.to_path_buf()` copies the printed results folder path.
        let results_folder: PathBuf = shell.results_folder().to_path_buf();
        // `wait_for_marker` reads the hold stand-in's process number and group.
        let hold_text: String = wait_for_marker(&hold_marker);
        let (_hold_pid, group): (i32, i32) = parse_process_and_group(&hold_text);
        // `thread::sleep(SETTLE_WAIT)` lets any wrongly started target segment finish.
        thread::sleep(SETTLE_WAIT);
        // `read_results` reads the results present while the hold segment still runs.
        let results: BTreeMap<String, String> = read_results(&results_folder);
        assert!(
            !results.contains_key(segment_name),
            "switched-off segment {segment_name} writes no result: {results:?}"
        );
        assert!(
            !run_marker.exists(),
            "switched-off segment {segment_name} starts no run list"
        );
        // `close_input` closes the test's end of bash's input pipe.
        shell.close_input();
        // `wait_for` waits for the worker group to disappear.
        let close_label: String = format!("{segment_name} worker group ended after pipe close");
        wait_for(&close_label, WAIT_LIMIT, || {
            return processes_in_group(group).is_empty();
        });
        // `wait` reaps bash and returns its status.
        let status = shell.wait();
        assert!(status.success(), "bash fixture ended cleanly: {status}");
    }
}

/// Closing the liveness pipe ends every child the code-backed readers start.
#[test]
fn code_backed_children_end_with_the_workers_group() {
    // `for segment_name in CHILD_STARTING_SEGMENTS` checks every reader that starts a command.
    for segment_name in CHILD_STARTING_SEGMENTS {
        // `format!` gives each fixture its own name.
        let fixture_name: String = format!("code-{segment_name}-children");
        // `WorkerScratch::new` makes the disposable folders and environment.
        let mut scratch = WorkerScratch::new(&fixture_name);
        // `scratch.dir` makes the working folder the prompt shows.
        let folder: PathBuf = scratch.dir("project");
        // `write_switch_marker` switches this segment on.
        write_switch_marker(&scratch, &folder, segment_name);
        // `prepare_slow_child_stand_in` writes a slow stand-in that records its process, child and group.
        let child_marker: PathBuf =
            prepare_slow_child_stand_in(&mut scratch, &folder, segment_name);
        // `write_switched_configuration` switches only this segment on, with no hold segment.
        write_switched_configuration(&scratch, segment_name, false);
        // `start_in_bash` starts real bash holding the liveness pipe.
        let mut shell = scratch.start_in_bash(&folder, "hold", None);
        // `wait_for_marker` waits until the slow stand-in has written its three process numbers.
        let marker_text: String = wait_for_marker(&child_marker);
        let (process_number, child_number, group): (i32, i32, i32) =
            parse_child_and_group(&marker_text);
        // `process_exists` checks both the tool process and its child are alive before the pipe closes.
        assert!(
            process_exists(process_number),
            "{segment_name} tool process is running before the pipe closes"
        );
        assert!(
            process_exists(child_number),
            "{segment_name} tool child is running before the pipe closes"
        );
        // `close_input` closes the test's end of bash's input pipe.
        shell.close_input();
        // `wait_for` waits for the worker's whole group to disappear.
        let close_label: String = format!("{segment_name} code-backed child group ended");
        wait_for(&close_label, WAIT_LIMIT, || {
            return processes_in_group(group).is_empty();
        });
        // `process_exists` checks both recorded processes are gone.
        assert!(
            !process_exists(process_number),
            "{segment_name} tool process ended with the worker's group"
        );
        assert!(
            !process_exists(child_number),
            "{segment_name} tool child ended with the worker's group"
        );
        // `wait` reaps bash and returns its status.
        let status = shell.wait();
        assert!(status.success(), "bash fixture ended cleanly: {status}");
    }
}

/// The Terraform segment reads its workspace and runs neither `terraform` nor `tofu`.
#[test]
fn terraform_entry_uses_the_workspace_and_runs_no_command() {
    // `WorkerScratch::new` makes the disposable folders and environment.
    let mut scratch = WorkerScratch::new("terraform-no-command");
    // `scratch.dir` makes the working folder the prompt shows.
    let folder: PathBuf = scratch.dir("project");
    // `write_switch_marker` switches the Terraform segment on.
    write_switch_marker(&scratch, &folder, "terraform");
    // `prepare_segment_inputs` sets `TF_WORKSPACE`.
    prepare_segment_inputs(&mut scratch, &folder, "terraform");
    // The marker records if either Terraform command wrongly starts.
    let terraform_marker: PathBuf = scratch.path().join("terraform-command-marker");
    set_marker_variable(&mut scratch, TERRAFORM_MARKER_VARIABLE, &terraform_marker);
    // Both stand-ins write the same marker path from the environment.
    let command_body: &str =
        "printf 'ran\\n' > \"$ASYNC_PROMPT_TEST_TERRAFORM_MARKER\"\nprintf 'Terraform v1.0.0\\n'\n";
    scratch.write_stand_in("terraform", command_body);
    scratch.write_stand_in("tofu", command_body);
    // `prepare_hold` keeps the worker alive while the workspace result is read.
    let hold_marker: PathBuf = prepare_hold(&mut scratch, &folder);
    // `write_switched_configuration` switches Terraform on with the shared marker file.
    write_switched_configuration(&scratch, "terraform", true);
    // `start_in_bash` starts real bash holding the liveness pipe.
    let mut shell = scratch.start_in_bash(&folder, "hold", Some(&hold_marker));
    // `.to_path_buf()` copies the printed results folder path.
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    // `wait_for_marker` reads the hold stand-in's process number and group.
    let hold_text: String = wait_for_marker(&hold_marker);
    let (_hold_pid, group): (i32, i32) = parse_process_and_group(&hold_text);
    // `expected_segment_value` returns the workspace name the fixture set.
    let expected: String = expected_segment_value("terraform");
    // `wait_for` waits for the Terraform workspace result.
    wait_for(
        "terraform workspace result in the results folder",
        WAIT_LIMIT,
        || {
            let results: BTreeMap<String, String> = read_results(&results_folder);
            return results.get("terraform").map(String::as_str) == Some(expected.as_str());
        },
    );
    // The workspace result is present.
    let results: BTreeMap<String, String> = read_results(&results_folder);
    assert_eq!(
        results.get("terraform").map(String::as_str),
        Some(expected.as_str())
    );
    // Neither Terraform command stand-in ran.
    assert!(
        !terraform_marker.exists(),
        "terraform runs no command for its default text"
    );
    // `close_input` closes the test's end of bash's input pipe.
    shell.close_input();
    // `wait_for` waits for the worker group to disappear.
    wait_for(
        "terraform worker group ended after pipe close",
        WAIT_LIMIT,
        || {
            return processes_in_group(group).is_empty();
        },
    );
    // `wait` reaps bash and returns its status.
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}

/// The shipped default's empty `package` entry reads a manifest version.
#[test]
fn package_entry_without_switches_reads_a_manifest_version() {
    // `WorkerScratch::new` makes the disposable folders and environment.
    let mut scratch = WorkerScratch::new("package-default-entry");
    // `scratch.dir` makes the working folder the prompt shows.
    let folder: PathBuf = scratch.dir("project");
    // `prepare_segment_inputs` writes the package manifest with the stand-in version.
    prepare_segment_inputs(&mut scratch, &folder, "package");
    // `prepare_hold` keeps the worker alive while the package result is read.
    let hold_marker: PathBuf = prepare_hold(&mut scratch, &folder);
    // `write_package_default_configuration` leaves the shipped default's empty package entry intact.
    write_package_default_configuration(&scratch);
    // `start_in_bash` starts real bash holding the liveness pipe.
    let mut shell = scratch.start_in_bash(&folder, "hold", Some(&hold_marker));
    // `.to_path_buf()` copies the printed results folder path.
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    // `wait_for_marker` reads the hold stand-in's process number and group.
    let hold_text: String = wait_for_marker(&hold_marker);
    let (_hold_pid, group): (i32, i32) = parse_process_and_group(&hold_text);
    // `expected_segment_value` returns the package version the manifest holds.
    let expected: String = expected_segment_value("package");
    // `wait_for` waits for the package manifest result.
    wait_for("package result in the results folder", WAIT_LIMIT, || {
        let results: BTreeMap<String, String> = read_results(&results_folder);
        return results.get("package").map(String::as_str) == Some(expected.as_str());
    });
    // The package result is present with the manifest's version.
    let results: BTreeMap<String, String> = read_results(&results_folder);
    assert_eq!(
        results.get("package").map(String::as_str),
        Some(expected.as_str())
    );
    // `close_input` closes the test's end of bash's input pipe.
    shell.close_input();
    // `wait_for` waits for the worker group to disappear.
    wait_for(
        "package worker group ended after pipe close",
        WAIT_LIMIT,
        || {
            return processes_in_group(group).is_empty();
        },
    );
    // `wait` reaps bash and returns its status.
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}
