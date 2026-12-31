//! What:
//!  Replay the captured parallel Git worker launch cases against the compiled executable.
//! Why:
//!  The TypeScript corpus fixes ordered output,
//!  call records and refusal behavior that the concrete Rust bindings must match.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(runBinary(testCase.input), testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Import the shared fixture runner and normalizers.
#[path = "run_parallel_git_commands_support/run_parallel_git_commands_fixture_runner.rs"]
mod run_parallel_git_commands_fixture_runner;
/// Import the concrete runner helpers used by both tests.
use crate::run_parallel_git_commands_fixture_runner::{
    expand_placeholders,
    load_fixture,
    materialize_case,
    normalize_shared_inspector_call,
    normalize_text,
    normalize_value,
    repository_root,
    run_case,
    scratch,
    string_array,
    string_pairs,
};
/// Import the record builder for the compiled proof identity test.
use git_policy_cli_mutation::planted_evidence_record::planted_controls_passed_record;
/// Import the compact JSON serializer for the proof record bytes.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
/// Import the shared limit defaults used by the proof record.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::default_container_limits;
/// Import JSON values for captured comparisons.
use serde_json::Value;
/// Import file creation and reading for fixture observations.
use std::fs;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Read the call log and normalize every recorded call.
/// Why:
///  The expected calls include complete environments with only documented root and token replacements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(calls).trim().split('\n').map(JSON.parse).map(normalize)
/// ```
fn normalized_calls(
    root: &Path,
    root_text: &str,
    repo_text: &str,
) -> Value {
    let calls_text: String = fs::read_to_string(root.join("fake-state").join("calls.jsonl"))
        .expect("the fixture call log is readable");
    let mut calls: Vec<Value> = Vec::new();
    for line in calls_text.lines() {
        if line.is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).expect("each call log line is JSON");
        let normalized: Value = normalize_value(&parsed, root_text, repo_text);
        calls.push(normalize_shared_inspector_call(normalized));
    }
    return Value::Array(calls);
}

/// What:
///  Observe the directories each case asked to check after the run.
/// Why:
///  Directory creation order and failure timing are captured behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// observeDirectories.filter((relative) => existsSync(join(root, relative)))
/// ```
fn observed_directories(
    root: &Path,
    input: &Value,
) -> Value {
    let mut present: Vec<Value> = Vec::new();
    for relative in string_array(&input["observeDirectories"]) {
        if root.join(relative.as_str()).exists() {
            present.push(Value::String(relative));
        }
    }
    return Value::Array(present);
}

/// What:
///  Replay every captured case through the compiled Rust executable.
/// Why:
///  Status,
///  both streams,
///  stand-in calls and observed directories must match the TypeScript capture byte for byte after normalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) assert.deepEqual(observe(testCase), testCase.expected);
/// ```
#[test]
fn captured_parallel_git_worker_cases_match_the_executable() {
    let fixture: Value = load_fixture();
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("the parallel fixture holds cases");
    assert!(!cases.is_empty(), "the parallel fixture holds cases");
    let repo_text: String = repository_root().to_string_lossy().into_owned();
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let root = scratch("case-");
        materialize_case(root.path(), input);
        let root_text: String = fs::canonicalize(root.path())
            .expect("the case root is canonical")
            .to_string_lossy()
            .into_owned();
        let output = run_case(root.path(), root_text.as_str(), repo_text.as_str(), input);
        let status: i64 = match output.status.code() {
            Some(code) => i64::from(code),
            None => -1,
        };
        assert_eq!(
            status,
            expected["status"]
                .as_i64()
                .expect("expected status is a whole number"),
            "case {name}: exit status differs"
        );
        let stdout_text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            normalize_text(stdout_text.as_str(), root_text.as_str(), repo_text.as_str()),
            expected["stdout"]
                .as_str()
                .expect("expected stdout is text"),
            "case {name}: stdout differs"
        );
        assert_eq!(
            normalize_text(stderr_text.as_str(), root_text.as_str(), repo_text.as_str()),
            expected["stderr"]
                .as_str()
                .expect("expected stderr is text"),
            "case {name}: stderr differs"
        );
        assert_eq!(
            normalized_calls(root.path(), root_text.as_str(), repo_text.as_str()),
            expected["calls"],
            "case {name}: stand-in calls differ"
        );
        assert_eq!(
            observed_directories(root.path(), input),
            expected["directories"],
            "case {name}: observed directories differ"
        );
    }
}

/// What:
///  Check that a proof record built with the compiled identity skips the controls unit.
/// Why:
///  The concrete launcher must pass `running_planted_harness_id()` and the compiled controls table to proof lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writePlantedControlsRecord({ evidence, record }); // harness = plantedHarnessId
/// const run = await launch(); expect(run.stdout).toContain('proved by'); expect(run.calls).not.toContain('systemd-run planted')
/// ```
#[test]
fn compiled_proof_identity_proves_the_controls_and_skips_the_planted_unit() {
    let fixture: Value = load_fixture();
    let input: Value = fixture["cases"][0]["input"].clone();
    let root = scratch("proof-");
    materialize_case(root.path(), &input);
    let root_text: String = fs::canonicalize(root.path())
        .expect("the proof root is canonical")
        .to_string_lossy()
        .into_owned();
    let repo_text: String = repository_root().to_string_lossy().into_owned();
    let image_pairs = string_pairs(&input["images"]);
    let image_id: String = image_pairs
        .first()
        .expect("the success case names one image")
        .1
        .clone();
    let controls = git_policy_cli_mutation::planted_guards_controls::planted_controls();
    let harness: String =
        git_policy_cli_mutation::planted_proof_identity::running_planted_harness_id();
    let limits = default_container_limits();
    let limit_arguments: Vec<String> = vec![
        format!("--memory={}", limits.memory),
        format!("--cpus={}", limits.cpus),
        format!("--pids-limit={}", limits.pids_limit),
    ];
    let record = planted_controls_passed_record(
        image_id.as_str(),
        limit_arguments.as_slice(),
        controls.as_slice(),
        harness.as_str(),
    );
    let record_text: String = stringify_compact(&record);
    let evidence_folder: PathBuf = root
        .path()
        .join("work")
        .join("package")
        .join("git-policy")
        .join("cli")
        .join("target")
        .join("verification")
        .join("native-mutation-proof");
    fs::create_dir_all(evidence_folder.as_path()).expect("the proof evidence folder is created");
    fs::write(
        evidence_folder.join("planted-controls-passed.json"),
        record_text.as_bytes(),
    )
    .expect("the proof record is written");
    let output = run_case(root.path(), root_text.as_str(), repo_text.as_str(), &input);
    assert_eq!(output.status.code(), Some(0), "proved launch exits zero");
    let stdout_raw: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stdout_text: String =
        normalize_text(stdout_raw.as_str(), root_text.as_str(), repo_text.as_str());
    let record_path: String = expand_placeholders(
        "<root>/work/package/git-policy/cli/target/verification/native-mutation-proof/planted-controls-passed.json",
        root_text.as_str(),
        repo_text.as_str(),
    );
    let normalized_record_path: String =
        normalize_text(record_path.as_str(), root_text.as_str(), repo_text.as_str());
    let expected_line: String = format!(
        "Planted controls for image {image_id}: proved by {normalized_record_path}; no controls unit started, and each campaign unit logs that record."
    );
    assert!(
        stdout_text.contains(expected_line.as_str()),
        "stdout names the proving record: {stdout_text}"
    );
    let calls: Value = normalized_calls(root.path(), root_text.as_str(), repo_text.as_str());
    let mut campaign_starts: usize = 0;
    for call in calls.as_array().expect("calls are an array") {
        let program: &str = call["program"].as_str().expect("call program is text");
        assert!(
            program != "systemctl",
            "no controls unit is inspected when a record proves it"
        );
        if program == "systemd-run" {
            campaign_starts += 1;
            let arguments: Vec<String> = string_array(&call["args"]);
            for argument in arguments {
                assert!(
                    !argument.contains("-planted-"),
                    "no planted controls unit starts when a record proves it"
                );
                assert!(
                    !argument.contains("NATIVE_MUTATION_PLANTED_UNITS="),
                    "proved controls offer no coordination entry to campaign units"
                );
            }
        }
    }
    assert_eq!(campaign_starts, 1, "exactly one campaign unit starts");
}

/// A launch whose systemctl is missing refuses with its actionable error and never panics.
#[test]
fn launch_without_systemctl_reports_actionable_error_without_panicking() {
    let fixture: Value = load_fixture();
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("the parallel fixture holds cases");
    let test_case = cases
        .iter()
        .find(|entry| {
            return entry["name"].as_str()
                == Some("launches the planted controls unit and the campaign unit");
        })
        .expect("the successful launch case exists");
    let input: &Value = &test_case["input"];
    let root = scratch("missing-systemctl-");
    materialize_case(root.path(), input);
    fs::remove_file(root.path().join("fake-bin").join("systemctl"))
        .expect("the fixture systemctl link is removed");
    let root_text: String = fs::canonicalize(root.path())
        .expect("the case root is canonical")
        .to_string_lossy()
        .into_owned();
    let repo_text: String = repository_root().to_string_lossy().into_owned();
    let output = run_case(root.path(), root_text.as_str(), repo_text.as_str(), input);
    assert_eq!(
        output.status.code(),
        Some(1),
        "a missing systemctl is a refusal"
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        !stderr.contains("panicked"),
        "stderr must not carry a panic: {stderr}"
    );
    assert!(
        stderr.contains("could not inspect user unit"),
        "stderr names the inspected unit: {stderr}"
    );
    assert!(
        stderr.contains("spawn systemctl ENOENT"),
        "stderr names the failed start: {stderr}"
    );
    assert_eq!(
        stderr.matches("spawn systemctl ENOENT").count(),
        1,
        "the failed start is named once: {stderr}"
    );
}
