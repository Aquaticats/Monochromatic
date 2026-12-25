//! What:
//!  Replaying one committed workflow case through the real Rust binary with a
//!  disposable repository template and native inert stand-ins.
//! Why:
//!  Each captured TypeScript result is the oracle for the Rust binary's status,
//!  stdout,
//!  stderr,
//!  recorded calls,
//!  evidence files and context cleanup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // spawn run_test_container with local PATH and compare normalized results
//! ```

/// Import ordered environment maps.
use std::collections::BTreeMap;
/// Import filesystem operations for case artifacts.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import process spawning.
use std::process::Command;

/// Import JSON value and map types.
use serde_json::{
    Map,
    Value,
};

/// Import the materialization and normalization helpers.
use crate::test_container_workflow_fixtures::string_list;
use crate::test_container_workflow_materialize::{
    install_stand_ins,
    materialize_repository,
    validate_local_environment,
};
use crate::test_container_workflow_normalize::{
    normalize_text_with_runs,
    reorder_concurrent_container_lines,
};

/// Create one disposable replay root under the package target directory.
fn scratch_root() -> tempfile::TempDir {
    let manifest_directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let base: PathBuf = manifest_directory.join("target/test-container-workflow-tests");
    fs::create_dir_all(base.as_path()).expect("replay scratch base exists");
    return tempfile::Builder::new()
        .prefix("case-")
        .tempdir_in(base.as_path())
        .expect("replay scratch root is created");
}

/// Read each stand-in call line from the local log.
fn recorded_calls(
    log_path: &Path,
    root: &Path,
    run_ids: &[String],
) -> Value {
    let text: String = fs::read_to_string(log_path).unwrap_or_default();
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).expect("stand-in call is JSON");
        let role: String = parsed["role"]
            .as_str()
            .expect("call role is a string")
            .to_string();
        let arguments = string_list(&parsed["args"]);
        let mut normalized_args: Vec<Value> = Vec::new();
        for argument in arguments {
            normalized_args.push(Value::String(normalize_text_with_runs(
                argument.as_str(),
                root,
                run_ids,
            )));
        }
        let mut call = Map::new();
        call.insert("role".to_string(), Value::String(role));
        call.insert("args".to_string(), Value::Array(normalized_args));
        calls.push(Value::Object(call));
    }
    return Value::Array(calls);
}

/// Find the evidence directory names of one replay.
fn run_ids_of(root: &Path) -> Vec<String> {
    let verification: PathBuf = root.join("package/git-policy/cli/target/verification");
    let mut run_ids: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(verification.as_path()) {
        for entry_result in entries {
            let entry = entry_result.expect("evidence entry reads");
            if entry.file_type().expect("evidence type reads").is_dir() {
                run_ids.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
    }
    return run_ids;
}

/// Find the single evidence directory and read its normalized record files.
fn evidence_files_of(
    root: &Path,
    run_ids: &[String],
) -> (Value, bool) {
    let verification: PathBuf = root.join("package/git-policy/cli/target/verification");
    let mut evidence_directories: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = fs::read_dir(verification.as_path()) {
        for entry_result in entries {
            let entry = entry_result.expect("evidence entry reads");
            if entry.file_type().expect("evidence type reads").is_dir() {
                evidence_directories.push(entry.path());
            }
        }
    }
    evidence_directories.sort();
    let mut files = Map::new();
    if let Some(directory) = evidence_directories.first() {
        for name in [
            "manifest.json",
            "passed.json",
            "host-seccomp.json",
            "gate-container-seccomp.json",
        ] {
            let path: PathBuf = directory.join(name);
            if path.is_file() {
                let text: String = fs::read_to_string(path.as_path()).expect("evidence file reads");
                files.insert(
                    name.to_string(),
                    Value::String(normalize_text_with_runs(text.as_str(), root, run_ids)),
                );
            }
        }
    }
    let monochromatic: PathBuf = root.join("package/git-policy/cli/node_modules/.monochromatic");
    let mut remaining: bool = false;
    if let Ok(entries) = fs::read_dir(monochromatic.as_path()) {
        for entry_result in entries {
            let entry = entry_result.expect("scratch entry reads");
            let name: String = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("monochromatic-git-policy-cli-test-")
                || name.starts_with("monochromatic-git-policy-cli-base-")
            {
                remaining = true;
            }
        }
    }
    return (Value::Object(files), !remaining);
}

/// Run one captured case through the workflow binary and answer its actual normalized result object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replayCase(case): { status; stdout; stderr; calls; evidenceFiles; contextRemoved }
/// ```
pub fn replay_case(case: &Value) -> Value {
    let root_directory = scratch_root();
    let root: &Path = root_directory.path();
    materialize_repository(root);
    let bin_directory: PathBuf = install_stand_ins(root);
    validate_local_environment(bin_directory.as_path(), root);
    let input: &Value = &case["input"];
    let arguments: Vec<String> = string_list(&input["args"]);
    let scenario_path: PathBuf = root.join("state/scenario.json");
    fs::write(
        scenario_path.as_path(),
        serde_json::to_string(&input["scenario"]).expect("scenario serializes"),
    )
    .expect("scenario file is written");
    let log_path: PathBuf = root.join("state/calls.jsonl");
    fs::write(log_path.as_path(), b"").expect("call log starts empty");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        "PATH".to_string(),
        bin_directory.to_string_lossy().into_owned(),
    );
    environment.insert(
        "HOME".to_string(),
        root.join("home").to_string_lossy().into_owned(),
    );
    environment.insert(
        "XDG_RUNTIME_DIR".to_string(),
        root.join("runtime").to_string_lossy().into_owned(),
    );
    environment.insert("CONTAINER_LIMIT_DISK_WEIGHT".to_string(), "off".to_string());
    environment.insert(
        "WORKFLOW_STANDIN_LOG".to_string(),
        log_path.to_string_lossy().into_owned(),
    );
    environment.insert(
        "WORKFLOW_STANDIN_STATE".to_string(),
        root.join("state").to_string_lossy().into_owned(),
    );
    environment.insert(
        "WORKFLOW_STANDIN_SCENARIO".to_string(),
        scenario_path.to_string_lossy().into_owned(),
    );
    environment.insert(
        "WORKFLOW_STANDIN_ROOT".to_string(),
        root.to_string_lossy().into_owned(),
    );
    environment.insert(
        "WORKFLOW_STANDIN_TOOLCHAIN_RUSTC".to_string(),
        root.join("fixture-toolchain/bin/rustc")
            .to_string_lossy()
            .into_owned(),
    );
    if let Some(tag) = input["tag"].as_str() {
        environment.insert("GIT_POLICY_NATIVE_IMAGE_TAG".to_string(), tag.to_string());
    }
    let working_directory: PathBuf = root.join("package/git-policy/cli");
    let output = Command::new(env!("CARGO_BIN_EXE_run_test_container"))
        .args(arguments.as_slice())
        .current_dir(working_directory.as_path())
        .env_clear()
        .envs(environment)
        .output()
        .expect("workflow binary runs");
    let status: i64 = i64::from(output.status.code().unwrap_or(-1));
    let stdout_text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let run_ids: Vec<String> = run_ids_of(root);
    let (evidence_files, context_removed) = evidence_files_of(root, run_ids.as_slice());
    let mut actual = Map::new();
    actual.insert("status".to_string(), Value::from(status));
    let normalized_stdout: String = normalize_text_with_runs(
        stdout_text.as_str(),
        root,
        run_ids.as_slice(),
    );
    actual.insert(
        "stdout".to_string(),
        Value::String(reorder_concurrent_container_lines(
            normalized_stdout.as_str(),
        )),
    );
    actual.insert(
        "stderr".to_string(),
        Value::String(normalize_text_with_runs(
            stderr_text.as_str(),
            root,
            run_ids.as_slice(),
        )),
    );
    actual.insert(
        "calls".to_string(),
        recorded_calls(log_path.as_path(), root, run_ids.as_slice()),
    );
    actual.insert("evidenceFiles".to_string(), evidence_files);
    actual.insert("contextRemoved".to_string(), Value::Bool(context_removed));
    return Value::Object(actual);
}

/// Build the expected normalized result object from one fixture case.
pub fn expected_case_value(case: &Value) -> Value {
    let expected: &Value = &case["expected"];
    let mut stderr: String = expected["warnings"]
        .as_str()
        .expect("warnings is a string")
        .to_string();
    if let Some(error) = expected["error"].as_object() {
        let name: &str = error["name"].as_str().expect("error name");
        let message: &str = error["message"].as_str().expect("error message");
        stderr.push_str(format!("{name}: {message}\n").as_str());
    }
    let expected_stdout: &str = expected["stdout"].as_str().expect("stdout is a string");
    let mut value = Map::new();
    value.insert("status".to_string(), expected["status"].clone());
    value.insert(
        "stdout".to_string(),
        Value::String(reorder_concurrent_container_lines(expected_stdout)),
    );
    value.insert("stderr".to_string(), Value::String(stderr));
    value.insert("calls".to_string(), expected["calls"].clone());
    value.insert(
        "evidenceFiles".to_string(),
        expected["evidenceFiles"].clone(),
    );
    value.insert(
        "contextRemoved".to_string(),
        expected["contextRemoved"].clone(),
    );
    return Value::Object(value);
}
