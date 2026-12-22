//! What:
//!  Runs one captured concurrent image case through the real Rust binary.
//! Why:
//!  The same runner body,
//!  production layer and native stand-in programs replay every captured action and refusal
//!  without Podman,
//!  an image build or a Node process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // materialize mirror; write responses; spawn binary with isolated env; compare normalized outputs
//! ```

/// Import the ordered environment map.
use std::collections::BTreeMap;
/// Import process spawning for one isolated case.
use std::process::{
    Command,
    Output,
};
/// Import borrowed paths.
use std::path::Path;
/// Import JSON values for inputs and expectations.
use serde_json::Value;

/// Import corpus field readers.
use crate::fixture_json::{
    object,
    text,
};
/// Import mirror and response materialization.
use crate::fixture_tree::{
    create_case_root,
    materialize_mirror,
    write_responses,
};
/// Import normalization helpers.
use crate::normalize::{
    normalize_elapsed_seconds,
    normalize_text,
    parse_report,
    read_invocations,
    scratch_entries,
};

/// Build the complete isolated child environment of one case.
///
/// What:
///  sets PATH to the stand-in bin,
///  temporary and home folders,
///  the disk-weight switch to off and the case environment values;
///  its sibling inheriting the test process would leak host settings.
/// Why:
///  each captured case ran with the same fixed environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { PATH: join(root, 'bin'), HOME: ..., CONTAINER_LIMIT_DISK_WEIGHT: 'off', ...caseEnvironment };
/// ```
pub fn case_environment(
    root: &Path,
    case_environment: &Value,
) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("PATH"),
        root.join("bin").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("HOME"),
        root.join("home").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        root.join("runtime").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("TMPDIR"),
        root.join("tmp").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
        String::from("off"),
    );
    environment.insert(
        String::from("CONCURRENT_IMAGE_STANDIN_DIR"),
        root.join("standin").to_string_lossy().into_owned(),
    );
    if let Some(object) = case_environment.as_object() {
        for (name, value) in object {
            if let Some(text_value) = value.as_str() {
                environment.insert(name.clone(), String::from(text_value));
            }
        }
    }
    return environment;
}

/// Spawn the Rust runner binary for one case root.
///
/// What:
///  clears inherited variables and sets the case environment,
///  runs from the mirror's package directory with the given arguments.
/// Why:
///  the binary resolves repository paths from that package working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(binary, args, { cwd: join(root, 'package/git-policy/cli'), env: caseEnvironment });
/// ```
fn spawn_runner(
    root: &Path,
    arguments: &[String],
    environment: &BTreeMap<String, String>,
) -> Output {
    return Command::new(env!("CARGO_BIN_EXE_run_concurrent_suite"))
        .args(arguments)
        .current_dir(root.join("package/git-policy/cli"))
        .env_clear()
        .envs(environment)
        .output()
        .expect("run_concurrent_suite starts");
}

/// Build a JSON string array from owned strings.
///
/// What:
///  returns one `Value::Array` of `Value::String`;
///  its sibling a slice borrow would need cloning after the value moves.
/// Why:
///  argument arrays are compared inside JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// words.map((word) => word)
/// ```
fn strings_value(words: &[String]) -> Value {
    let values: Vec<Value> = words
        .iter()
        .map(|word| return Value::String(word.clone()))
        .collect();
    return Value::Array(values);
}

/// Assert one captured case against the real binary run.
///
/// What:
///  materializes the disposable mirror,
///  runs the binary,
///  compares status,
///  stdout,
///  success stderr,
///  rejection name and message,
///  invocations and scratch cleanup;
///  its sibling comparing raw stderr on rejection would fail on Node stack frames.
/// Why:
///  the corpus is the oracle for every captured action and refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertCase(case) { ... }
/// ```
pub fn assert_captured_case(case: &Value) {
    let id: &str = text(case, "id");
    let input: &Value = object(case, "input");
    let expected: &Value = object(case, "expected");
    let arguments: Vec<String> = match input.get("arguments").and_then(Value::as_array) {
        Some(list) => list
            .iter()
            .map(|item| return item.as_str().expect("argument is a string").to_owned())
            .collect(),
        None => panic!("case {id} holds input arguments"),
    };
    let environment_input: &Value = input
        .get("environment")
        .expect("case input holds an environment object");
    let responses: &Value = input
        .get("standInResponses")
        .expect("case input holds stand-in responses");
    let root_guard = create_case_root(id);
    let root = root_guard.path();
    materialize_mirror(root);
    write_responses(root, responses);
    let environment: BTreeMap<String, String> = case_environment(root, environment_input);
    let output: Output = spawn_runner(root, arguments.as_slice(), &environment);
    let stdout_raw: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr_raw: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let stdout: String = normalize_elapsed_seconds(
        normalize_text(stdout_raw.as_str(), root).as_str(),
    );
    assert_eq!(
        stdout,
        text(expected, "stdout"),
        "case {id} stdout; stderr {stderr_raw:?}"
    );
    let expected_status: i64 = expected
        .get("status")
        .and_then(Value::as_i64)
        .expect("case expected status is an integer");
    assert_eq!(
        output.status.code(),
        Some(expected_status as i32),
        "case {id} status; stderr {stderr_raw:?}"
    );
    let expected_error: &Value = expected
        .get("error")
        .expect("case expected holds error field");
    let actual_report: Option<Value> = parse_report(stderr_raw.as_str(), root);
    match expected_error.is_null() {
        true => {
            assert_eq!(actual_report, None, "case {id} reports no error");
            let stderr: String = normalize_text(stderr_raw.as_str(), root);
            assert_eq!(stderr, text(expected, "stderr"), "case {id} stderr");
        }
        false => {
            let report: Value = match actual_report {
                Some(value) => value,
                None => panic!("case {id} report is present in stderr {stderr_raw:?}"),
            };
            assert_eq!(
                report.get("name").and_then(Value::as_str),
                Some(text(expected_error, "name")),
                "case {id} error name"
            );
            assert_eq!(
                report.get("message").and_then(Value::as_str),
                Some(text(expected_error, "message")),
                "case {id} error message"
            );
        }
    }
    let actual_invocations: Vec<Value> = read_invocations(root);
    let expected_invocations: Vec<Value> = expected
        .get("invocations")
        .and_then(Value::as_array)
        .expect("case expected invocations is an array")
        .clone();
    assert_eq!(
        Value::Array(actual_invocations),
        Value::Array(expected_invocations),
        "case {id} invocations"
    );
    let expected_scratch: Vec<String> = expected
        .get("scratchEntriesAfter")
        .and_then(Value::as_array)
        .expect("case expected scratch entries is an array")
        .iter()
        .map(|item| return item.as_str().expect("scratch entry is a string").to_owned())
        .collect();
    assert_eq!(
        strings_value(scratch_entries(root).as_slice()),
        strings_value(expected_scratch.as_slice()),
        "case {id} scratch cleanup"
    );
}
