//! What:
//!  Replays the captured rejection cases through the runnable `run_fuzz_container` binary.
//! Why:
//!  The CLI flag parsing,
//!  exit status and stderr report must match the captured TypeScript process behavior
//!  before a shared nextest downloader is needed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node bin/container.ts --bogus; // exits 1 with NativeVerificationError on stderr
//! ```

use crate::fuzz_command_support::environment_for;
use crate::fuzz_command_support::load_fixture;
use crate::fuzz_command_support::make_project;
use crate::fuzz_command_support::outcome::outcome_value;
use crate::fuzz_command_support::strings;
use serde_json::Value;
use std::process::{
    Command,
    Stdio,
};

const BINARY_CASE_IDS: [&str; 5] = [
    "unknown-option-refused",
    "unknown-target-refused",
    "non-nightly-rustc-refused",
    "missing-base-image-refused",
    "cargo-vendor-missing-mapping-refused",
];

#[test]
fn binary_rejection_cases_match_the_capture() {
    let fixture: Value = load_fixture();
    let cases = fixture["cliCases"].as_array().expect("cli cases array");
    let mut seen: usize = 0;
    for case in cases {
        let id: &str = case["id"].as_str().expect("case id");
        if !BINARY_CASE_IDS.contains(&id) {
            continue;
        }
        seen += 1;
        let arguments: Vec<String> = strings(&case["args"]);
        let project = make_project(id);
        let environment = environment_for(&project, &case["environment"]);
        let mut command = Command::new(env!("CARGO_BIN_EXE_run_fuzz_container"));
        command.args(arguments.as_slice());
        command.current_dir(project.source.as_path());
        command.env_clear();
        for (name, value) in &environment {
            command.env(name, value);
        }
        command.stdin(Stdio::null());
        let output = command.output().expect("run_fuzz_container binary starts");
        let status: i64 = i64::from(output.status.code().unwrap_or(-1));
        let stdout = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        let actual: Value = outcome_value(&project, status, stdout.as_str(), stderr.as_str());
        assert_eq!(
            actual, case["outcome"],
            "binary case {id} must match its normalized outcome"
        );
    }
    assert_eq!(seen, BINARY_CASE_IDS.len());
}

#[test]
fn binary_reports_a_failed_nextest_download_and_cleans_its_context() {
    let project = make_project("binary-nextest-missing");
    let environment = environment_for(&project, &Value::Null);
    let mut command = Command::new(env!("CARGO_BIN_EXE_run_fuzz_container"));
    command.arg("--build-only");
    command.current_dir(project.source.as_path());
    command.env_clear();
    for (name, value) in &environment {
        command.env(name, value);
    }
    // The program downloads for real,
    // so a proxy address nothing listens on keeps this test off the network.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let closed = listener.local_addr().expect("the local address");
    drop(listener);
    command.env("HTTPS_PROXY", format!("http://{closed}"));
    command.stdin(Stdio::null());
    let output = command.output().expect("run_fuzz_container binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let release = git_policy_cli_container_tests::source_snapshot_nextest::nextest_release_for_working_directory(
        project.source.as_path(),
    )
    .expect("the project lock names the nextest release");
    assert!(
        stderr.contains(format!("Error: Downloading {} failed: ", release.url).as_str()),
        "stderr was: {stderr}"
    );
    let scratch = project
        .temporary
        .path()
        .join("project/node_modules/.monochromatic/git-policy-fuzz");
    let remaining: Vec<String> = std::fs::read_dir(scratch)
        .map(|entries| {
            return entries
                .filter_map(|entry| return entry.ok())
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .collect();
        })
        .unwrap_or_default();
    assert!(
        remaining.is_empty(),
        "context folders cleaned: {remaining:?}"
    );
}
