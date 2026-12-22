//! What:
//!  Replays the captured gate container run fixtures through the native stand-in podman.
//! Why:
//!  The corpus freezes arguments,
//!  printed lines,
//!  started IDs,
//!  memory watch hook order,
//!  removal on every path,
//!  deadline and cleanup outcomes and refusal messages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await runGateContainer(case.input);
//! expect(observed).toEqual(case.expected);
//! ```

use super::gate_child_fixture_support::FixtureNaming;
use super::gate_child_fixture_support::FixtureMemory;
use super::gate_child_fixture_support::assert_runtime_tail;
use super::gate_child_fixture_support::helper_program;
use super::gate_child_fixture_support::identity_of;
use super::gate_child_fixture_support::materialize_root;
use super::gate_child_fixture_support::memory_from_fixture;
use super::gate_child_fixture_support::naming_from_fixture;
use super::gate_child_fixture_support::normalize_root;
use super::gate_child_fixture_support::object_value;
use super::gate_child_fixture_support::read_fixture;
use super::gate_child_fixture_support::scratch_dir;
use super::gate_child_fixture_support::strings;
use git_policy_cli_container_tests::gate_child_container::GateChildRunContainerRequest;
use git_policy_cli_container_tests::gate_child_container::run_gate_container;
use git_policy_cli_container_tests::gate_child_error::NativeVerificationError;
use git_policy_cli_container_tests::gate_child_types::GateChildProcessOutcome;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Place one stand-in podman link to the native helper in a disposable bin folder.
fn install_podman(bin_dir: &Path) {
    fs::create_dir_all(bin_dir).expect("podman bin folder exists");
    let link: PathBuf = bin_dir.join("podman");
    std::os::unix::fs::symlink(helper_program(), link.as_path())
        .expect("podman helper link is made");
}

/// Build the stand-in podman environment from one fixture scenario.
fn podman_environment(
    case: &Value,
    root: &Path,
    bin_dir: &Path,
    log_path: &Path,
) -> BTreeMap<String, String> {
    let scenario: &Value = &case["input"]["scenario"];
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let existing: String = std::env::var("PATH").unwrap_or_default();
    environment.insert(
        String::from("PATH"),
        format!("{}:{existing}", bin_dir.display()),
    );
    environment.insert(
        String::from("HOME"),
        root.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        root.to_string_lossy().into_owned(),
    );
    environment.insert(String::from("GATE_CHILD_PODMAN"), String::from("1"));
    environment.insert(
        String::from("GATE_LOG"),
        log_path.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("GATE_ID"),
        "3f2a9c1e".repeat(8),
    );
    environment.insert(
        String::from("GATE_WRITE_ID"),
        if scenario["writeId"].as_bool() == Some(true) {
            String::from("1")
        } else {
            String::from("0")
        },
    );
    if scenario["writeEmptyId"].as_bool() == Some(true) {
        environment.insert(String::from("GATE_WRITE_EMPTY_ID"), String::from("1"));
    }
    if scenario["sleep"].as_bool() == Some(true) {
        environment.insert(String::from("GATE_HANG"), String::from("1"));
    }
    if scenario["ignoreTerm"].as_bool() == Some(true) {
        environment.insert(String::from("GATE_IGNORE_TERM"), String::from("1"));
    }
    if scenario["descendant"].as_bool() == Some(true) {
        environment.insert(String::from("GATE_DESCENDANT"), String::from("1"));
    }
    if scenario["overflow"].as_bool() == Some(true) {
        environment.insert(String::from("GATE_OVERFLOW"), String::from("1"));
    }
    if let Some(exit_code) = scenario["exit"].as_u64() {
        environment.insert(String::from("GATE_EXIT"), exit_code.to_string());
    }
    if let Some(stdout) = scenario["stdout"].as_str()
        && !stdout.is_empty()
    {
        environment.insert(String::from("GATE_STDOUT"), stdout.to_owned());
    }
    if let Some(stderr) = scenario["stderr"].as_str()
        && !stderr.is_empty()
    {
        environment.insert(String::from("GATE_STDERR"), stderr.to_owned());
    }
    if let Some(rm_exit) = scenario["rmExit"].as_u64() {
        environment.insert(String::from("GATE_RM_EXIT"), rm_exit.to_string());
    }
    return environment;
}

/// Read the stand-in podman argument log and normalize each path argument.
fn recorded_calls(
    log_path: &Path,
    root: &Path,
) -> Value {
    let text: String = fs::read_to_string(log_path).unwrap_or_default();
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let words: Vec<String> = serde_json::from_str::<Vec<String>>(line)
            .expect("logged argument array is JSON");
        let normalized: Vec<String> = words
            .into_iter()
            .map(|word| return normalize_root(word.as_str(), root))
            .collect();
        calls.push(Value::Array(
            normalized
                .into_iter()
                .map(|word| return Value::String(word))
                .collect(),
        ));
    }
    return Value::Array(calls);
}

/// Build the JSON outcome object of one successful container client answer.
fn process_outcome_value(outcome: &GateChildProcessOutcome) -> Value {
    let mut map = serde_json::Map::new();
    if let Some(code) = outcome.status {
        map.insert(String::from("status"), Value::from(code));
    }
    if let Some(signal) = outcome.signal {
        map.insert(String::from("signal"), Value::from(signal));
    }
    map.insert(
        String::from("stdout"),
        Value::String(outcome.stdout.clone()),
    );
    map.insert(
        String::from("stderr"),
        Value::String(outcome.stderr.clone()),
    );
    return Value::Object(map);
}

/// Turn the container answer into the captured JSON shape.
fn container_answer_value(
    answer: &Result<GateChildProcessOutcome, NativeVerificationError>,
    expected: &Value,
) -> Value {
    return match answer {
        Ok(outcome) => object_value(vec![
            ("ok", Value::Bool(true)),
            ("outcome", process_outcome_value(outcome)),
        ]),
        Err(error) => {
            let expected_message: Option<&str> = expected
                .get("error")
                .and_then(|value| return value.get("message"))
                .and_then(Value::as_str);
            let message: String = match expected_message {
                Some(text) if text.contains("<runtime-error>") => {
                    assert_runtime_tail(error.message(), text);
                    text.to_owned()
                }
                _ => error.message().to_owned(),
            };
            return object_value(vec![
                ("ok", Value::Bool(false)),
                (
                    "error",
                    object_value(vec![
                        ("name", Value::String(error.name().to_owned())),
                        ("message", Value::String(message)),
                    ]),
                ),
            ]);
        }
    };
}

#[tokio::test]
async fn container_run_fixture_cases_match() {
    let fixture: Value = read_fixture("container-run.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("container run cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let tree = scratch_dir("container-run-");
        let bin_dir: PathBuf = tree.path().join("bin");
        install_podman(bin_dir.as_path());
        let log_path: PathBuf = tree.path().join("podman-arguments.jsonl");
        fs::write(log_path.as_path(), "").expect("argument log starts empty");
        let cid_file: String = materialize_root(
            input["cidFile"].as_str().expect("cid file"),
            tree.path(),
        );
        let scenario: &Value = &input["scenario"];
        if scenario["writeId"].as_bool() == Some(true)
            && scenario["writeEmptyId"].as_bool() != Some(true)
        {
            fs::write(cid_file.as_str(), format!("{}\n", "3f2a9c1e".repeat(8)))
                .expect("pre-written cid file exists");
        }
        let environment: BTreeMap<String, String> =
            podman_environment(case, tree.path(), bin_dir.as_path(), log_path.as_path());
        let identity = identity_of(&input["identity"]);
        let naming: FixtureNaming = naming_from_fixture(&input["naming"]);
        let killed_line: Option<String> = input["killedLine"].as_str().map(str::to_owned);
        let memory: FixtureMemory = memory_from_fixture(killed_line);
        let limits: Vec<String> = strings(&input["limits"]);
        let args: Vec<String> = strings(&input["args"]);
        let deadline: u64 = input["deadlineMilliseconds"]
            .as_u64()
            .expect("deadline milliseconds");
        let mut started: Vec<String> = Vec::new();
        let mut printed: Vec<String> = Vec::new();
        let mut started_sink = |id: &str| started.push(id.to_owned());
        let mut lines_sink = |line: &str| printed.push(line.to_owned());
        let answer = run_gate_container(GateChildRunContainerRequest {
            cid_file: cid_file.as_str(),
            identity: &identity,
            limits: limits.as_slice(),
            args: args.as_slice(),
            capture: input["capture"].as_bool().expect("capture flag"),
            allow_failure: input["allowFailure"].as_bool().expect("allow failure flag"),
            deadline_milliseconds: deadline,
            environment: Some(&environment),
            on_started: Some(&mut started_sink),
            naming: &naming,
            memory: &memory,
            lines: &mut lines_sink,
        })
        .await;
        let mut actual: Value = container_answer_value(&answer, expected);
        if let Some(object) = actual.as_object_mut() {
            object.insert(
                String::from("calls"),
                recorded_calls(log_path.as_path(), tree.path()),
            );
            object.insert(
                String::from("started"),
                Value::Array(
                    started
                        .into_iter()
                        .map(|id| return Value::String(id))
                        .collect(),
                ),
            );
            object.insert(
                String::from("lines"),
                Value::Array(
                    printed
                        .into_iter()
                        .map(|line| return Value::String(line))
                        .collect(),
                ),
            );
            object.insert(
                String::from("watched"),
                Value::Array(
                    memory
                        .watched
                        .borrow()
                        .clone()
                        .into_iter()
                        .map(|id| return Value::String(id))
                        .collect(),
                ),
            );
            object.insert(
                String::from("stopped"),
                Value::Bool(memory.stopped.get()),
            );
        }
        assert_eq!(actual, *expected, "container run case {name}");
    }
}
