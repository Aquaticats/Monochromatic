//! What:
//!  Captured-fixture controls for consumer helpers and suite entry behavior.
//! Why:
//!  Filter splitting,
//!  seed parsing,
//!  Git release parsing and trace loading mirror the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('splitFilter'), describe('parseSeed'), describe('installedGitVersion')
//! ```

#[path = "concurrent_catalog_consumer_suite_tests.rs"]
mod suite_tests;

use super::{
    INSTALLED_GIT_PATH,
    installed_git_version,
    load_commit_shape_trace,
    parse_installed_git_version,
    split_filter,
};
use crate::seeded_random::parse_seed;
use serde_json::Value;
use std::future::Future;
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// What:
///  Run one future on a current-thread Tokio runtime.
/// Why:
///  Consumer async entries are tested without a long-lived runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await promise;
/// ```
fn block_on<F: Future>(future: F) -> F::Output {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the current-thread test runtime builds");
    return runtime.block_on(future);
}

/// What:
///  Read the captured behavior fixture document.
/// Why:
///  It holds the consumer helper input and output cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('behavior-cases.json', 'utf8'))
/// ```
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-catalog/behavior-cases.json"
    ))
    .expect("the behavior fixture is JSON");
}

/// What:
///  Check every captured splitFilter case.
/// Why:
///  Commas and JavaScript whitespace trim exactly as the TypeScript helper does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of splitFilter) expect(splitFilter(row.input)).toEqual(row.output);
/// ```
#[test]
fn split_filter_matches_captured_cases() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["consumer"]["splitFilter"]
        .as_array()
        .expect("splitFilter cases are a list");
    for test_case in cases {
        let input: &str = test_case["input"].as_str().expect("input is text");
        let expected: Vec<String> = test_case["output"]
            .as_array()
            .expect("output is a list")
            .iter()
            .map(|entry| {
                return entry.as_str().expect("entry is text").to_owned();
            })
            .collect();
        assert_eq!(split_filter(input), expected, "splitFilter({input:?})");
    }
}

/// What:
///  Check every captured parseSeed case and fresh callback counts.
/// Why:
///  The consumer uses the captured parser for E2E_SEED.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of parseSeed) expect(parseSeed(row)).toEqual(...);
/// ```
#[test]
fn parse_seed_consumer_cases_and_fresh_counts_match() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["consumer"]["parseSeed"]
        .as_array()
        .expect("parseSeed cases are a list");
    for test_case in cases {
        let text: &str = test_case["text"].as_str().expect("seed text is text");
        let fresh_value: f64 = test_case["freshResult"]
            .as_f64()
            .expect("fresh result is numeric");
        let expected_calls: u64 = test_case["freshCalls"]
            .as_u64()
            .expect("fresh calls is an integer");
        let calls = AtomicUsize::new(0);
        let parsed = parse_seed(text, || {
            calls.fetch_add(1, Ordering::SeqCst);
            return fresh_value;
        });
        assert_eq!(
            calls.load(Ordering::SeqCst) as u64,
            expected_calls,
            "fresh calls for {text:?}"
        );
        if let Some(output) = test_case.get("output") {
            let value = parsed.expect("the captured seed parses");
            assert_eq!(
                value.seed,
                output["seed"].as_f64().expect("seed is numeric"),
                "seed for {text:?}"
            );
            assert_eq!(
                value.generated,
                output["generated"].as_bool().expect("generated is boolean"),
                "generated for {text:?}"
            );
        } else {
            let error = parsed.expect_err("the captured seed is rejected");
            assert_eq!(
                error.name(),
                test_case["error"]["name"].as_str().expect("error name"),
                "error name for {text:?}"
            );
            assert_eq!(
                error.message(),
                test_case["error"]["message"]
                    .as_str()
                    .expect("error message"),
                "error message for {text:?}"
            );
        }
    }
}

/// What:
///  Check every captured installed Git release parsing case.
/// Why:
///  Platform suffixes and missing releases must match the TypeScript parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of installedGitVersion) expect(await installedGitVersion()).toEqual(...);
/// ```
#[test]
fn installed_git_version_parser_matches_captured_cases() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["consumer"]["installedGitVersion"]
        .as_array()
        .expect("installedGitVersion cases are a list");
    for test_case in cases {
        let id: &str = test_case["id"].as_str().expect("case id is text");
        let stdout: &str = test_case["stdout"].as_str().expect("stdout is text");
        let expected: &Value = &test_case["expected"];
        let parsed = parse_installed_git_version(stdout, "<git>");
        if let Some(release) = expected.get("release") {
            assert_eq!(
                parsed,
                Ok(release.as_str().expect("release is text").to_owned()),
                "{id}"
            );
        } else {
            let error = parsed.expect_err("the captured error line is rejected");
            assert_eq!(
                expected["error"]["name"].as_str().expect("error name"),
                "Error",
                "{id}"
            );
            assert_eq!(
                error,
                expected["error"]["message"]
                    .as_str()
                    .expect("error message"),
                "{id}"
            );
        }
    }
}

/// What:
///  Check the installed Git constant and a failed version query.
/// Why:
///  A missing executable returns a boundary error naming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await installedGitVersion()
/// ```
#[test]
fn installed_git_version_refuses_missing_executable() {
    assert_eq!(INSTALLED_GIT_PATH, "/usr/bin/git");
    let parent: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&parent).expect("the crate target folder exists");
    let root = tempfile::tempdir_in(parent).expect("a disposable folder is created");
    let missing: PathBuf = root.path().join("no-such-git");
    let error = block_on(installed_git_version(
        missing.to_str().expect("the path is UTF-8"),
    ))
    .expect_err("a missing executable is refused");
    assert!(
        error.contains("no-such-git"),
        "error {error:?} names the executable"
    );
}

/// What:
///  Check committed trace loading and its missing-file refusal.
/// Why:
///  The consumer validates the committed trace document before suite execution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertCommitShapeTrace(JSON.parse(await readFile('commit-shape-trace.json', 'utf8')))
/// ```
#[test]
fn trace_loader_reads_committed_trace_and_refuses_missing_file() {
    let trace_path: PathBuf =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../cli/e2e/commit-shape-trace.json");
    let trace =
        load_commit_shape_trace(trace_path.as_path()).expect("the committed trace validates");
    assert_eq!(trace.schema_version, 1);
    assert_eq!(trace.commits.len() as u64, trace.commit_count);
    let missing: PathBuf =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/no-such-trace.json");
    let error =
        load_commit_shape_trace(missing.as_path()).expect_err("a missing trace file is refused");
    assert!(error.contains("read trace"));
}
