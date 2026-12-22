//! What:
//!  Replaying the container seccomp profile fixture cases and the shortened podman query controls.
//! Why:
//!  Each captured case runs the production reporter seam against a native stand-in podman,
//!  writes disposable evidence files and compares arguments,
//!  lines,
//!  files and refusals.

/// Import the shared fixture helpers and refusal assertions.
use super::{
    assert_profile_error,
    normalize_root,
    read_fixture_text,
    scratch_directory,
    strings,
};
/// Import the production podman reporter seam.
use git_policy_cli_container_tests::gate_profile_podman_report::PlainPodmanSecurity;
/// Import the container seccomp profile function under test.
use git_policy_cli_container_tests::gate_profile_syscall_profile::syscall_profile_for_the_gate_containers;
/// Import the JSON fixture value type.
use serde_json::Value;
/// Import file and directory operations for disposable evidence folders.
use std::fs;
/// Import path types for joined host and evidence paths.
use std::path::{
    Path,
    PathBuf,
};

/// Resolve a container case's host profile text when the case writes one.
///
/// What:
///     reads `profileFile` from the fixture directory or returns `profileText`;
///     its sibling absence means the host profile stays absent.
/// Why:
///     the missing-host-profile and no-filter cases write no host file.
fn optional_profile_text(input: &Value) -> Option<String> {
    if let Some(file_name) = input["profileFile"].as_str() {
        return Some(read_fixture_text(file_name));
    }
    if let Some(text) = input["profileText"].as_str() {
        return Some(text.to_string());
    }
    return None;
}

/// Replace `<root>` placeholders inside a fixture JSON value with the disposable root text.
///
/// What:
///     recursively substitutes strings,
///     arrays and object members.
/// Why:
///     the recorded podman report names the host profile created under the disposable root.
fn fill_root(
    value: &Value,
    root: &Path,
) -> Value {
    let root_text: String = root.to_string_lossy().into_owned();
    return match value {
        Value::String(text) => Value::String(text.replace("<root>", root_text.as_str())),
        Value::Array(items) => {
            let mut result: Vec<Value> = Vec::new();
            for item in items {
                // What: `push` adds the filled child value in order.
                // Why:  arrays keep their fixture order.
                result.push(fill_root(item, root));
            }
            Value::Array(result)
        }
        Value::Object(members) => {
            let mut result: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in members {
                // What: `insert` stores the filled member under the same key.
                // Why:  object member names stay unchanged.
                result.insert(key.clone(), fill_root(item, root));
            }
            Value::Object(result)
        }
        other => other.clone(),
    };
}

/// List the regular files in an evidence folder,
/// sorted by name.
///
/// What:
///     returns name and UTF-8 text pairs;
///     directory entries and an absent folder yield none.
/// Why:
///     precreated directories test write failures but are not evidence file content.
fn evidence_files(directory: &Path) -> Vec<(String, String)> {
    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(directory) {
        for entry_result in entries {
            let entry = entry_result.expect("evidence entry reads");
            let path: PathBuf = entry.path();
            if path.is_file() {
                // What: `to_string_lossy` converts the directory entry name to text.
                // Why:  expected fixture keys are text file names.
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
    }
    names.sort();
    let mut files: Vec<(String, String)> = Vec::new();
    for name in names {
        let path: PathBuf = directory.join(name.as_str());
        let text: String = fs::read_to_string(path.as_path()).expect("evidence file is UTF-8");
        // What: `push` stores the file's name and bytes as text.
        // Why:  the caller compares them against the fixture map.
        files.push((name, text));
    }
    return files;
}

/// Compare the actual evidence files against the fixture's expected map.
///
/// What:
///     checks the count and every expected file's exact text.
/// Why:
///     both the host profile copy and the derived profile are run artifacts.
fn assert_evidence_files(
    expected: &Value,
    actual: &[(String, String)],
    case_name: &str,
) {
    let expected_files = expected["evidenceFiles"]
        .as_object()
        .expect("evidenceFiles expectation");
    assert_eq!(
        actual.len(),
        expected_files.len(),
        "case {case_name} evidence file count"
    );
    for (name, text) in actual {
        let expected_text: &str = expected_files
            .get(name.as_str())
            .expect("expected evidence file exists")
            .as_str()
            .expect("expected evidence text");
        assert_eq!(
            text.as_str(),
            expected_text,
            "case {case_name} evidence file {name}"
        );
    }
}

/// Compare the recorded stand-in podman invocation against the fixture.
///
/// What:
///     checks the exact argument array and marker environment,
///     or that no invocation exists.
/// Why:
///     the container profile writer must call podman with the captured words.
fn assert_podman_invocation(
    expected: &Value,
    invocation_path: &Path,
    case_name: &str,
) {
    match expected.get("podmanInvocation") {
        Some(expected_invocation) => {
            let text: String = fs::read_to_string(invocation_path)
                .expect("stand-in podman recorded its invocation");
            let actual: Value =
                serde_json::from_str(text.as_str()).expect("recorded invocation is JSON");
            assert_eq!(
                strings(&actual["args"]),
                strings(&expected_invocation["args"]),
                "case {case_name} podman invocation args"
            );
            assert_eq!(
                actual["marker"], expected_invocation["marker"],
                "case {case_name} podman invocation marker"
            );
        }
        None => {
            assert!(
                !invocation_path.exists(),
                "case {case_name} must record no podman invocation"
            );
        }
    }
}

/// Materialize and run one container profile fixture case.
///
/// What:
///     writes the host profile,
///     evidence directories and stand-in answer under a disposable root,
///     runs the container profile writer with the production podman reporter seam,
///     and compares the outcome,
///     evidence files and podman invocation.
/// Why:
///     every accepted arm and rejected input is checked against the TypeScript capture.
pub fn run_container_case(case: &Value) {
    let case_name: &str = case["name"].as_str().expect("case name");
    let input: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    let scratch = scratch_directory("gate-profile-container");
    let root: &Path = scratch.path();
    let host_relative: &str = input["hostProfilePath"]
        .as_str()
        .unwrap_or("host/containers/seccomp.json");
    let host_path: PathBuf = root.join(host_relative);
    if let Some(host_text) = optional_profile_text(input) {
        if let Some(parent) = host_path.parent() {
            // What: `create_dir_all` makes every missing parent folder.
            // Why:  a caught case may name a host profile below a new subfolder.
            fs::create_dir_all(parent).expect("host profile parent exists");
        }
        fs::write(host_path.as_path(), host_text.as_bytes()).expect("fixture host profile writes");
    }
    let evidence_directory: PathBuf = root.join("evidence");
    if input["evidenceExists"].as_bool() != Some(false) {
        fs::create_dir_all(evidence_directory.as_path())
            .expect("fixture evidence directory exists");
    }
    if let Some(precreated) = input["precreatedDirectories"].as_array() {
        for item in precreated {
            let relative: &str = item.as_str().expect("precreated path is text");
            // What: `create_dir_all` creates a directory at the precreated path.
            // Why:  a directory where a file write goes exercises the write refusal.
            fs::create_dir_all(root.join(relative)).expect("precreated directory exists");
        }
    }
    let answer_path: PathBuf = root.join("podman-answer.json");
    if let Some(podman_value) = input.get("podman")
        && !podman_value.is_null()
    {
        let filled: Value = fill_root(podman_value, root);
        let answer_text: String =
            serde_json::to_string(&filled).expect("stand-in answer serializes");
        fs::write(answer_path.as_path(), answer_text.as_bytes()).expect("stand-in answer writes");
    }
    let invocation_path: PathBuf = root.join("podman-invocation.json");
    let program_path: String = if input["podmanMissing"].as_bool() == Some(true) {
        root.join("missing-bin")
            .join("podman")
            .to_string_lossy()
            .into_owned()
    } else {
        env!("CARGO_BIN_EXE_gate_profile_podman_stand_in").to_string()
    };
    let marker: &str = input["environmentMarker"].as_str().unwrap_or("marker");
    let environment: Vec<(String, String)> = vec![
        (
            "GATE_PROFILE_CAPTURE_MARKER".to_string(),
            marker.to_string(),
        ),
        (
            "GATE_PROFILE_PODMAN_ANSWER_PATH".to_string(),
            answer_path.to_string_lossy().into_owned(),
        ),
        (
            "GATE_PROFILE_PODMAN_INVOCATION_PATH".to_string(),
            invocation_path.to_string_lossy().into_owned(),
        ),
    ];
    let reporter: PlainPodmanSecurity = PlainPodmanSecurity::with_program(program_path.as_str());
    let evidence_text: String = evidence_directory.to_string_lossy().into_owned();
    let outcome = syscall_profile_for_the_gate_containers(
        evidence_text.as_str(),
        &reporter,
        Some(environment.as_slice()),
    );
    if expected.get("errorName").and_then(Value::as_str).is_some() {
        let error = outcome.expect_err("fixture case must refuse");
        assert_profile_error(&error, expected, Some(root));
    } else {
        let profile = outcome.expect("fixture case must succeed");
        let mut actual_arguments: Vec<String> = Vec::new();
        for argument in &profile.arguments {
            // What: `normalize_root` replaces the disposable root with `<root>`.
            // Why:  fixture arguments hold logical paths.
            actual_arguments.push(normalize_root(argument.as_str(), root));
        }
        assert_eq!(
            actual_arguments,
            strings(&expected["arguments"]),
            "case {case_name} arguments"
        );
        let mut actual_lines: Vec<String> = Vec::new();
        for line in &profile.lines {
            // What: `normalize_root` replaces the disposable root with `<root>`.
            // Why:  fixture lines hold logical paths.
            actual_lines.push(normalize_root(line.as_str(), root));
        }
        assert_eq!(
            actual_lines,
            strings(&expected["lines"]),
            "case {case_name} lines"
        );
    }
    let actual_files: Vec<(String, String)> = evidence_files(evidence_directory.as_path());
    assert_evidence_files(expected, actual_files.as_slice(), case_name);
    assert_podman_invocation(expected, invocation_path.as_path(), case_name);
}
