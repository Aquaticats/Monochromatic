//! What:
//!  Replays every captured fresh-build step case with disposable crates and native stand-ins.
//! Why:
//!  the corpus pins the invocation order,
//!  artifact state,
//!  result records and refusals of the TypeScript buildFresh step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const item of cases) await assertReplay(item);
//! ```


/// Import the supervisor's bounded captured run for the probe process.
///
/// What:
///     `output_of_within_bound` captures the probe's stdout and stderr to anonymous files;
///     its sibling `Command::output` has no ceiling.
/// Why:
///     the probe's inherited cargo streams are exactly what the fixture compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawnSync(node, [runner, repoRoot, requestPath, resultPath])
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// Import `BTreeMap` for the probe request's explicit environment.
///
/// What:
///     `BTreeMap` owns the environment keys in stable order;
///     its sibling `HashMap` has no stable order.
/// Why:
///     the case environment stays local to the child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const environment: Record<string, string> = { ... };
/// ```
use std::collections::BTreeMap;

/// Import file,
/// path and process types for materializing the case.
///
/// What:
///     `fs` writes the plan,
///     request and planted artifact,
///     `Path`/`PathBuf` name the disposable root and files,
///     `Command`/`Stdio` start the probe;
///     their siblings are the fixture JSON helpers.
/// Why:
///     every case owns one disposable root and one probe process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mkdir(...); writeFile(...); spawn(...)
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};

/// Import the time ceiling for one probe run.
///
/// What:
///     `Duration` is the supervisor's ceiling unit;
///     its sibling `u64` milliseconds would leave the unit unnamed.
/// Why:
///     a stand-in case ends in milliseconds and a stuck one still ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: 30_000
/// ```
use std::time::Duration;

/// Import fixture helpers.
///
/// What:
///     `read_fixture`,
///     `scratch_dir`,
///     `materialize_package_tree`,
///     `write_plan`,
///     `read_invocations`,
///     `normalize_value`,
///     `normalize_text` and `assert_message_matches` replay one case;
///     their siblings compare the pure fixtures.
/// Why:
///     the case layout is shared by all captured build cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(readFileSync(...))
/// ```
use crate::fresh_build_support::{
    assert_message_matches,
    materialize_package_tree,
    normalize_text,
    normalize_value,
    read_fixture,
    read_invocations,
    scratch_dir,
    write_plan,
};
use serde_json::{
    Map,
    Value,
};

/// What:
///  `profile_directory` maps a fixture profile word to its target subdirectory.
/// Why:
///  planted artifacts and the artifact-after check use the profile's directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// profile === 'release' ? 'release' : 'debug'
/// ```
fn profile_directory(profile: &str) -> &'static str {
    if profile == "release" {
        return "release";
    }
    return "debug";
}

/// What:
///  `artifact_after_value` reads the artifact path into the captured present/content shape.
/// Why:
///  a case records both whether the path exists and its exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// existsSync(path) ? { present: true, content: readFileSync(path, 'utf8') } : { present: false }
/// ```
fn artifact_after_value(artifact_path: &Path) -> Value {
    // `object` is the present/content or absent record.
    let mut object: Map<String, Value> = Map::new();
    match fs::read_to_string(artifact_path) {
        Ok(content) => {
            object.insert(String::from("present"), Value::Bool(true));
            object.insert(String::from("content"), Value::String(content));
        }
        Err(_error) => {
            object.insert(String::from("present"), Value::Bool(false));
        }
    }
    return Value::Object(object);
}

/// What:
///  `replay_case` runs one captured build case and compares every recorded outcome.
/// Why:
///  each case verifies result or error,
///  artifact bytes,
///  invocation order and probe streams against the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function replayCase(name) { ... }
/// ```
fn replay_case(name: &str) {
    // `fixture` is the committed build case document.
    let fixture: Value = read_fixture("build.json");
    // `case` is the one named case in the document.
    let case: &Value = fixture["cases"]
        .as_array()
        .expect("build cases")
        .iter()
        .find(|item| return item["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("build fixture holds case {name}"));
    // `input` borrows the captured case input.
    let input: &Value = &case["input"];
    // `expected` borrows the captured case expectation.
    let expected: &Value = &case["expected"];
    // `scratch` is the disposable folder for this replay.
    let scratch = scratch_dir(name);
    // `root` is the canonical disposable case root.
    let root: PathBuf = fs::canonicalize(scratch.path()).expect("case root canonicalizes");
    // `missing_crate` says whether the package directory is absent.
    let missing_crate: bool = input["missingCrate"]
        .as_bool()
        .unwrap_or(false);
    if !missing_crate {
        materialize_package_tree(root.as_path());
    }
    // `profile` is the captured profile word.
    let profile: &str = input["profile"].as_str().expect("profile input");
    // `bin_name` is the captured executable name.
    let bin_name: &str = input["binName"].as_str().expect("binName input");
    // `directory` is the profile's target subdirectory.
    let directory: &str = profile_directory(profile);
    // `artifact_relative` is the artifact path relative to the crate.
    let artifact_relative: String = format!("target/{directory}/{bin_name}");
    // `artifact_path` is the absolute disposable artifact path.
    let artifact_path: PathBuf = root.join("crate").join(artifact_relative.as_str());
    if let Some(content) = input["existingArtifact"].as_str() {
        if let Some(parent) = artifact_path.parent() {
            fs::create_dir_all(parent).expect("planted artifact folder exists");
        }
        fs::write(artifact_path.as_path(), content).expect("planted artifact is written");
    }
    // `control` is the stand-in control directory holding plan and invocations.
    let control: PathBuf = root.join("stand-in");
    write_plan(control.as_path(), &input["standIn"], root.as_path());
    // `home` and `runtime` isolate the child process's user paths.
    let home: PathBuf = root.join("home");
    let runtime: PathBuf = root.join("runtime");
    fs::create_dir_all(home.as_path()).expect("case home exists");
    fs::create_dir_all(runtime.as_path()).expect("case runtime exists");
    // `environment` is the complete environment the children receive.
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    if let Ok(path_value) = std::env::var("PATH") {
        environment.insert(String::from("PATH"), path_value);
    }
    environment.insert(
        String::from("HOME"),
        home.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        runtime.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("FRESH_BUILD_STAND_IN_DIR"),
        control.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("FRESH_BUILD_ARTIFACT_REL"),
        artifact_relative,
    );
    // `cargo_program` is the native cargo stand-in binary path.
    let cargo_program: &str = env!("CARGO_BIN_EXE_fresh_build_cargo_stand_in");
    // `package_directory` is the crate folder, or an absent folder for the missing case.
    let package_directory: PathBuf = if missing_crate {
        root.join("missing")
    } else {
        root.join("crate")
    };
    // `request_object` is the JSON request the probe reads.
    let mut request_object: Map<String, Value> = Map::new();
    request_object.insert(
        String::from("packageDirectory"),
        Value::String(package_directory.to_string_lossy().into_owned()),
    );
    request_object.insert(
        String::from("cargoProgram"),
        Value::String(cargo_program.to_owned()),
    );
    request_object.insert(
        String::from("binName"),
        Value::String(bin_name.to_owned()),
    );
    request_object.insert(
        String::from("profile"),
        Value::String(profile.to_owned()),
    );
    // `environment_object` carries the child environment into the request.
    let mut environment_object: Map<String, Value> = Map::new();
    for (key, value) in &environment {
        environment_object.insert(key.clone(), Value::String(value.clone()));
    }
    request_object.insert(
        String::from("environment"),
        Value::Object(environment_object),
    );
    // `request_path` and `result_path` are the probe's two files.
    let request_path: PathBuf = root.join("request.json");
    let result_path: PathBuf = root.join("result.json");
    let request_text: String = serde_json::to_string_pretty(&Value::Object(request_object))
        .expect("probe request serializes");
    fs::write(request_path.as_path(), request_text + "\n").expect("probe request is written");
    // `command` starts the probe in its own process with a clean environment.
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_fresh_build_runner_probe"));
    command.arg(request_path.as_path());
    command.arg(result_path.as_path());
    command.env_clear();
    command.env("HOME", home.as_path());
    command.env("XDG_RUNTIME_DIR", runtime.as_path());
    command.stdin(Stdio::null());
    // `output` is the probe's captured status and inherited stand-in streams.
    let output: std::process::Output =
        output_of_within_bound(&mut command, Duration::from_secs(30))
            .expect("runner probe starts");
    assert!(output.status.success(), "case {name} probe exits successfully");
    // `result_text` is the result document the probe wrote.
    let result_text: String = fs::read_to_string(result_path.as_path())
        .expect("probe result is readable");
    // `result` is the parsed result document.
    let result: Value = serde_json::from_str(result_text.as_str()).expect("probe result is JSON");
    if result["ok"].as_bool() == Some(true) {
        // `actual_value` is the normalized built result record.
        let actual_value: Value =
            normalize_value(&result["value"], root.as_path(), cargo_program);
        assert_eq!(actual_value, expected["result"], "case {name} result");
    } else {
        // `actual_error` is the refusal record the probe wrote.
        let actual_error: &Value = &result["error"];
        // `expected_error` is the captured refusal record.
        let expected_error: &Value = &expected["error"];
        assert_eq!(
            actual_error["name"], expected_error["name"],
            "case {name} error class"
        );
        assert_message_matches(
            actual_error["message"].as_str().expect("actual error message"),
            expected_error["message"].as_str().expect("expected error message"),
            root.as_path(),
            cargo_program,
        );
    }
    assert_eq!(
        artifact_after_value(artifact_path.as_path()),
        expected["artifactAfter"],
        "case {name} artifact after"
    );
    // `actual_invocations` are the recorded calls with machine paths normalized.
    let mut actual_invocations: Vec<Value> = Vec::new();
    for invocation in read_invocations(control.as_path()) {
        actual_invocations.push(normalize_value(&invocation, root.as_path(), cargo_program));
    }
    assert_eq!(
        Value::Array(actual_invocations),
        expected["invocations"],
        "case {name} invocations"
    );
    // `stdout` and `stderr` decode the probe's inherited streams.
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    let expected_stdout: &str = expected["stdout"].as_str().expect("expected stdout");
    let expected_stderr: &str = expected["stderr"].as_str().expect("expected stderr");
    assert_eq!(
        normalize_text(stdout.as_str(), root.as_path(), cargo_program),
        normalize_text(expected_stdout, root.as_path(), cargo_program),
        "case {name} stdout"
    );
    assert_eq!(
        normalize_text(stderr.as_str(), root.as_path(), cargo_program),
        normalize_text(expected_stderr, root.as_path(), cargo_program),
        "case {name} stderr"
    );
}

/// Captured case:
/// accepted-dev-build.
#[test]
fn accepted_dev_build() {
    replay_case("accepted-dev-build");
}

/// Captured case:
/// accepted-removes-earlier-program.
#[test]
fn accepted_removes_earlier_program() {
    replay_case("accepted-removes-earlier-program");
}

/// Captured case:
/// accepted-removes-earlier-program-in-release.
#[test]
fn accepted_removes_earlier_program_in_release() {
    replay_case("accepted-removes-earlier-program-in-release");
}

/// Captured case:
/// accepted-dev-build-with-build-directory.
#[test]
fn accepted_dev_build_with_build_directory() {
    replay_case("accepted-dev-build-with-build-directory");
}

/// Captured case:
/// accepted-release-build.
#[test]
fn accepted_release_build() {
    replay_case("accepted-release-build");
}

/// Captured case:
/// rejected-foreign-target-directory.
#[test]
fn rejected_foreign_target_directory() {
    replay_case("rejected-foreign-target-directory");
}

/// Captured case:
/// rejected-workspace-without-this-package.
#[test]
fn rejected_workspace_without_this_package() {
    replay_case("rejected-workspace-without-this-package");
}

/// Captured case:
/// rejected-metadata-command-failed.
#[test]
fn rejected_metadata_command_failed() {
    replay_case("rejected-metadata-command-failed");
}

/// Captured case:
/// rejected-metadata-writes-not-json.
#[test]
fn rejected_metadata_writes_not_json() {
    replay_case("rejected-metadata-writes-not-json");
}

/// Captured case:
/// rejected-clean-command-failed.
#[test]
fn rejected_clean_command_failed() {
    replay_case("rejected-clean-command-failed");
}

/// Captured case:
/// rejected-build-command-failed.
#[test]
fn rejected_build_command_failed() {
    replay_case("rejected-build-command-failed");
}

/// Captured case:
/// rejected-build-killed-by-signal.
#[test]
fn rejected_build_killed_by_signal() {
    replay_case("rejected-build-killed-by-signal");
}

/// Captured case:
/// rejected-build-ended-with-no-program.
#[test]
fn rejected_build_ended_with_no_program() {
    replay_case("rejected-build-ended-with-no-program");
}

/// Captured case:
/// rejected-build-ended-with-no-program-with-build-directory.
#[test]
fn rejected_build_ended_with_no_program_with_build_directory() {
    replay_case("rejected-build-ended-with-no-program-with-build-directory");
}

/// Captured case:
/// rejected-missing-package-directory.
#[test]
fn rejected_missing_package_directory() {
    replay_case("rejected-missing-package-directory");
}
