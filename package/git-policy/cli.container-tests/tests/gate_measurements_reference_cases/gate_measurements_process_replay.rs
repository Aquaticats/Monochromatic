//! What:
//!  Replays the captured process label and container process cases against the Rust port.
//! Why:
//!  Process naming and heaviest-first ordering feed the peak reader's named processes.

/// Import the shared fixture helpers.
use super::gate_measurements_case_support::{
    error_outcome,
    json_object,
    strings,
    target_scratch,
    write_entries,
};
/// Import the process reader,
/// injected observation and label reader.
use git_policy_cli_container_tests::gate_measurements_processes::{
    ContainerProcess,
    ProcessRead,
    container_processes_with,
    process_label_of,
};
/// Import serde's JSON value type.
use serde_json::Value;
/// Import the input/output error type for the injected reader.
use std::io;
/// Import path types.
use std::path::PathBuf;

/// The deterministic process number the fixture's token stands for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const heldProcess = { pid: 4242, rssBytes: 4096, label: 'node -e' };
/// ```
const INJECTED_PID: u64 = 4_242;
/// The process number text the fixture's token stands for.
const INJECTED_PID_TEXT: &str = "4242";
/// The injected resident set size in bytes.
const INJECTED_RSS: u64 = 4_096;

/// Replay one process label case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// processLabelOf({ argv })
/// ```
fn replay_label(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let argv: Vec<String> = strings(&input["argv"]);
    let actual: Value = match process_label_of(argv.as_slice()) {
        Some(label) => json_object(vec![
            ("kind", Value::String(String::from("label"))),
            ("label", Value::String(label)),
        ]),
        None => json_object(vec![("kind", Value::String(String::from("no-label")))]),
    };
    assert_eq!(actual, *expected, "{id}");
}

/// Normalize one process into the fixture's recorded shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { pid: pid === child.pid ? '{{HELD_PID}}' : pid, rssBytes: '<POSITIVE_RSS>', label }
/// ```
fn process_to_json(process: &ContainerProcess) -> Value {
    assert!(process.rss_bytes > 0, "injected resident set is positive");
    let pid_value: Value = if process.pid == INJECTED_PID {
        Value::String(String::from("{{HELD_PID}}"))
    } else {
        Value::from(process.pid)
    };
    return json_object(vec![
        ("pid", pid_value),
        ("rssBytes", Value::String(String::from("<POSITIVE_RSS>"))),
        ("label", Value::String(process.label.clone())),
    ]);
}

/// Replay one container processes case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerProcesses({ cgroupPath, count })
/// ```
fn replay_processes(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let tree = target_scratch("processes-");
    let root_text: String = tree.path().to_string_lossy().into_owned();
    let entries = input
        .get("entries")
        .map(super::gate_measurements_case_support::array)
        .unwrap_or(&[]);
    write_entries(
        tree.path(),
        entries,
        &[
            ("{{CASE_DIR}}", root_text.as_str()),
            ("{{HELD_PID}}", INJECTED_PID_TEXT),
        ],
    );
    let relative: &str = input["cgroupPath"]
        .as_str()
        .expect("cgroupPath is a string");
    let cgroup_path: PathBuf = tree.path().join(relative);
    let count: usize = usize::try_from(input["count"].as_u64().expect("count is a number"))
        .expect("count fits usize");
    let mut read_process = |pid: &str| -> io::Result<Option<ProcessRead>> {
        if pid == INJECTED_PID_TEXT {
            return Ok(Some(ProcessRead {
                label: String::from("node -e"),
                rss_bytes: INJECTED_RSS,
            }));
        }
        return Ok(None);
    };
    let actual: Value =
        match container_processes_with(cgroup_path.as_path(), count, &mut read_process) {
            Ok(processes) => {
                let items: Vec<Value> = processes.iter().map(process_to_json).collect();
                json_object(vec![
                    ("ok", Value::Bool(true)),
                    ("processes", Value::Array(items)),
                ])
            }
            Err(error) => error_outcome(&error),
        };
    assert_eq!(actual, *expected, "{id}");
}

/// Replay one process operation,
/// answering whether this module handled it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (operation) { ... }
/// ```
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "processLabelOf" => replay_label(input, expected, id),
        "containerProcesses" => replay_processes(input, expected, id),
        _ => return false,
    }
    return true;
}
