//! What:
//!  Replay and execution controls for the campaign shell body.
//! Why:
//!  The captured corpus pins the one-line shell program,
//!  every rejection and the arguments a real shell delivers to the task.

use std::env;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};

/// Import the shared captured-program runner for the real shell execution.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of;

#[path = "mutation_units_support/fixture_basics.rs"]
mod fixture_basics;
#[path = "mutation_units_support/string_reader.rs"]
mod string_reader;
#[path = "mutation_units_support/number_reader.rs"]
mod number_reader;
#[path = "mutation_units_support/tooling_assert.rs"]
mod tooling_assert;

use fixture_basics::{
    load_fixture,
    text_field,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_shell_body::{
    ShellBodyRequest,
    build_shell_body,
};
use number_reader::unsigned_field;
use serde_json::Value;
use string_reader::string_list;
use tooling_assert::assert_tooling;

/// Build one shell request from the fixture input object.
fn shell_request_of(input: &Value) -> ShellBodyRequest {
    return ShellBodyRequest {
        log_base: String::from(text_field(input, "logBase")),
        attempts: unsigned_field(input, "attempts"),
        retry_marker: String::from(text_field(input, "retryMarker")),
        gate_slot_path: String::from(text_field(input, "gateSlotPath")),
        gate_slot_arguments: string_list(
            input
                .get("gateSlotArguments")
                .expect("gate slot arguments"),
        ),
        task: String::from(text_field(input, "task")),
        task_arguments: string_list(
            input
                .get("taskArguments")
                .expect("task arguments"),
        ),
    };
}

/// Find one system program on the test process PATH.
fn find_program(name: &str) -> PathBuf {
    // What: Walk each PATH entry looking for an executable file.
    // Why: The test symlinks native grep and printf instead of adding fixture scripts.
    let path_text: String = env::var("PATH").expect("PATH is set");
    for directory in path_text.split(':') {
        let candidate: PathBuf = Path::new(directory).join(name);
        if candidate.exists() {
            return candidate;
        }
    }
    panic!("program {name} exists on PATH");
}

/// Build the shell request for one execution row with the chosen log path and gate format.
fn execution_request(
    input: &Value,
    log_base: &str,
    gate_slot_path: &str,
) -> ShellBodyRequest {
    // What: Reuse the captured base fields and replace only the disposable paths.
    // Why: Task arguments,
    //  attempts and marker come from the captured row.
    return ShellBodyRequest {
        log_base: String::from(log_base),
        attempts: unsigned_field(input, "attempts"),
        retry_marker: String::from("FAILED   Unmutated baseline"),
        gate_slot_path: String::from(gate_slot_path),
        gate_slot_arguments: Vec::<String>::new(),
        task: String::from("//package/p/cli:native.mutation.scoped"),
        task_arguments: string_list(
            input
                .get("taskArguments")
                .expect("execution task arguments"),
        ),
    };
}

/// Execute one captured shell-body row and return its attempt count and delivered arguments.
async fn run_shell_body(input: &Value) -> (usize, Vec<String>) {
    // What: Create a disposable directory under the package build directory.
    // Why: Logs and native program symlinks stay out of the workspace and home.
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    let directory = tempfile::Builder::new()
        .prefix("mutation-units-shell-")
        .tempdir_in(base.as_path())
        .expect("shell row directory");
    let bin = directory.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("shell bin directory");
    // What: Stand in for rg with native grep and node with native printf.
    // Why: Both native utilities accept the invocation shape without a shell fixture script.
    symlink(find_program("grep").as_path(), bin.join("rg"))
        .expect("grep symlink");
    symlink(find_program("printf").as_path(), bin.join("node"))
        .expect("printf symlink");
    // What: Use a printf format as the gate path so each delivered argument ends with SOH.
    // Why: This records exact argument boundaries including spaces and newlines.
    let format_path: &str = "%s\u{001f}";
    let log_base_path: PathBuf = directory.path().join("campaign.log");
    let log_base: String = log_base_path.to_string_lossy().into_owned();
    let request = execution_request(input, log_base.as_str(), format_path);
    // What: Precreate marker logs for attempts whose call must request a rerun.
    // Why: The captured failUntil rows retry while the log holds the marker.
    let fail_until: u64 = unsigned_field(input, "failUntil");
    let attempts: u64 = request.attempts;
    let marked_attempts: u64 = if fail_until < attempts {
        fail_until
    } else {
        attempts
    };
    let mut number: u64 = 1;
    while number <= marked_attempts {
        let path: PathBuf = PathBuf::from(format!("{log_base}.{number}"));
        fs::write(path, "FAILED   Unmutated baseline\n").expect("marker log written");
        number += 1;
    }
    // What: Build and run the captured shell body under a real sh.
    // Why: The quoting contract is exercised by the shell itself.
    let body: String = build_shell_body(&request).expect("captured shell body builds");
    let existing_path: String = env::var("PATH").expect("PATH is set");
    let mut command: Command = Command::new("sh");
    command
        .arg("-c")
        .arg(body.as_str())
        .env("PATH", format!("{}:{existing_path}", bin.display()))
        .current_dir(directory.path())
        .stdin(Stdio::null());
    let output = output_of(&mut command).await.expect("sh runs");
    assert!(
        output.status.success(),
        "shell body exits cleanly: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    // What: Count the attempt log files the shell created.
    // Why: One log per attempt is the observable attempt count.
    let mut attempt_count: usize = 0;
    for entry in fs::read_dir(directory.path()).expect("shell directory readable") {
        let readable = entry.expect("shell entry readable");
        let name = readable.file_name();
        if name.to_string_lossy().starts_with("campaign.log.") {
            attempt_count += 1;
        }
    }
    // What: Read the first attempt log and strip any precreated marker line.
    // Why: The remaining SOH-separated words are the arguments printf received.
    let first_log: String = fs::read_to_string(format!("{log_base}.1"))
        .expect("first attempt log readable");
    let marker_prefix: &str = "FAILED   Unmutated baseline\n";
    let payload: &str = match first_log.strip_prefix(marker_prefix) {
        Some(rest) => rest,
        None => first_log.as_str(),
    };
    let mut delivered: Vec<String> = payload
        .split('\u{001f}')
        .map(String::from)
        .collect();
    // What: Drop the empty tail after the final separator.
    // Why: printf ends every argument with one separator.
    delivered.pop();
    return (attempt_count, delivered);
}

/// Every captured shell body build and execution row matches the Rust builder.
#[tokio::test]
async fn captured_shell_body_cases_match_the_fixture() {
    // What: Load the committed shell body corpus.
    // Why: Every row pins the body text or delivered arguments.
    let root: Value = load_fixture("shell-body.json");
    // What: Read every case row.
    // Why: Build and execution functions are dispatched by name.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("shell fixture cases");
    for row in cases {
        // What: Read the row identity and function name.
        // Why: Failures identify the exact captured row.
        let id: &str = text_field(row, "id");
        let function: &str = text_field(row, "function");
        let input: &Value = row.get("input").expect("shell row input");
        let expected: &Value = row
            .get("expected")
            .expect("shell row expected");
        if function == "buildShellBody" {
            let request = shell_request_of(input);
            match build_shell_body(&request) {
                Ok(body) => {
                    assert_eq!(
                        body.as_str(),
                        expected["value"]
                            .as_str()
                            .expect("expected body text"),
                        "{id}: body differs"
                    );
                }
                Err(error) => {
                    assert_tooling(&error, expected, id);
                }
            }
            continue;
        }
        // What: Execute one captured shell row and compare its count and arguments.
        // Why: The shell must deliver hostile values as literal arguments.
        let (count, delivered) = run_shell_body(input).await;
        assert_eq!(
            count as u64,
            unsigned_field(&expected["value"], "count"),
            "{id}: attempt count differs"
        );
        let expected_first = expected["value"]["first"]
            .as_array()
            .expect("expected first call array");
        let expected_delivered: Vec<Value> = expected_first[1..].to_vec();
        let actual_delivered: Vec<Value> = delivered
            .into_iter()
            .map(Value::String)
            .collect::<Vec<Value>>();
        assert_eq!(
            Value::Array(actual_delivered),
            Value::Array(expected_delivered),
            "{id}: delivered arguments differ"
        );
    }
}
