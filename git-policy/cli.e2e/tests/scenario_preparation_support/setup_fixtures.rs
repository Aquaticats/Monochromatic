//! What:
//!  Readers and shared assertions for the scenario setup fixture corpus.
//! Why:
//!  Seed,
//!  amend and partial staging controls share one parser,
//!  one normalization and the same repository fact reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture readers for fixtures/scenario-preparation/scenario_setup_cases.json
//! ```

/// Import the shared record types and ledger normalization.
/// What:
///     `CapturedInvocation`,
///     `ExpectedLedger` and `normalized_ledger` define the compared shapes.
/// Why:
///     Expected rows and actual state use one normalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalizedLedger } from './records.ts';
/// ```
use super::records::{
    CapturedInvocation,
    ExpectedLedger,
    normalized_ledger,
};

/// Import real Git fact readers.
/// What:
///     These helpers read heads,
///     messages and tracked paths from the disposable repository.
/// Why:
///     Every setup case verifies actual repository effects as well as records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGit } from './real-git-fixture.ts';
/// ```
use super::git_fixtures::{
    run_git,
    words,
};
use git_policy_cli_e2e::concurrent_report_ledger::WorkloadLedger;
use git_policy_cli_e2e::trace_replay_planning::TraceReplaySeed;
use serde_json::Value;
use std::path::Path;

/// What:
///  Read the committed scenario setup fixture.
/// Why:
///  Every setup control compares against the same captured TypeScript corpus.
pub fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../../fixtures/scenario-preparation/scenario_setup_cases.json"
    ))
    .expect("the scenario preparation setup fixture is JSON");
}

/// What:
///  Convert captured file rows into path and text pairs.
/// Why:
///  Setup repositories write these exact initial bytes.
pub fn files_of(value: &Value) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = Vec::new();
    for file in value.as_array().expect("fixture files are a list") {
        files.push((
            file["path"]
                .as_str()
                .expect("a file names its path")
                .to_owned(),
            file["text"]
                .as_str()
                .expect("a file names its text")
                .to_owned(),
        ));
    }
    return files;
}

/// What:
///  Convert captured seed rows into typed trace replay seeds.
/// Why:
///  Trace seeding consumes the shared seed record.
pub fn seeds_of(case: &Value) -> Vec<TraceReplaySeed> {
    let mut seeds: Vec<TraceReplaySeed> = Vec::new();
    for row in case["seeds"].as_array().expect("a seed case has seeds") {
        seeds.push(TraceReplaySeed {
            path: row["path"]
                .as_str()
                .expect("a seed names its path")
                .to_owned(),
            binary: row["binary"].as_bool().expect("a seed names binary"),
            size: row["size"].as_f64().expect("a seed names its size"),
        });
    }
    return seeds;
}

/// What:
///  Parse the expected normalized ledger of one case.
/// Why:
///  Actual ledger snapshots compare directly against the fixture record.
pub fn expected_ledger(expected: &Value) -> ExpectedLedger {
    return serde_json::from_value(expected["ledger"].clone()).expect("the expected ledger parses");
}

/// What:
///  Parse the expected invocation rows of one case.
/// Why:
///  Command args,
///  directories and environments are compared against the captured calls.
pub fn expected_invocations(expected: &Value) -> Vec<CapturedInvocation> {
    return serde_json::from_value(expected["invocations"].clone())
        .expect("the expected invocations parse");
}

/// What:
///  Parse a captured string array.
/// Why:
///  Tracked file lists and hook vectors are compared as exact string lists.
pub fn string_list(value: &Value) -> Vec<String> {
    return serde_json::from_value(value.clone()).expect("a fixture string list parses");
}

/// What:
///  Read the fixture worktree HEAD commit ID.
/// Why:
///  Setup cases assert the exact deterministic commit before and after changes.
pub async fn head(root: &Path) -> String {
    let output: String = run_git(
        root,
        &words(&["rev-parse", "HEAD"]),
        root.join("repo").as_path(),
    )
    .await;
    return output.trim().to_owned();
}

/// What:
///  Read the fixture parent commit ID.
/// Why:
///  Seed and amend cases assert their new commit sits on the seeded parent.
pub async fn parent_head(root: &Path) -> String {
    let output: String = run_git(
        root,
        &words(&["rev-parse", "HEAD^"]),
        root.join("repo").as_path(),
    )
    .await;
    return output.trim().to_owned();
}

/// What:
///  Read the bare remote main branch commit ID.
/// Why:
///  Both setup commit helpers push their new commit upstream.
pub async fn remote_head(root: &Path) -> String {
    let remote: String = root.join("remote.git").to_string_lossy().into_owned();
    let output: String = run_git(
        root,
        &words(&["--git-dir", remote.as_str(), "rev-parse", "refs/heads/main"]),
        root,
    )
    .await;
    return output.trim().to_owned();
}

/// What:
///  Read the exact latest commit message text.
/// Why:
///  Setup commits must use the captured message.
pub async fn commit_message(root: &Path) -> String {
    return run_git(
        root,
        &words(&["log", "-1", "--format=%B"]),
        root.join("repo").as_path(),
    )
    .await;
}

/// What:
///  Assert the captured invocation rows equal the recorded calls.
/// Why:
///  This covers exact arguments,
///  hook event selection and complete environments.
pub fn assert_invocations(
    name: &str,
    actual: Vec<CapturedInvocation>,
    expected: &Value,
) {
    assert_eq!(actual, expected_invocations(expected), "{name} invocations");
}

/// What:
///  Assert the normalized ledger matches the fixture.
/// Why:
///  Setup steps must record the same worktree,
///  staging and auxiliary state as TypeScript.
pub fn assert_ledger(
    name: &str,
    ledger: &WorkloadLedger,
    expected: &Value,
) {
    assert_eq!(
        normalized_ledger(ledger),
        expected_ledger(expected),
        "{name} ledger"
    );
}
