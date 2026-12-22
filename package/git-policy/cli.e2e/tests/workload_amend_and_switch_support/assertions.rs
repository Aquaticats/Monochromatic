//! What:
//!  Comparisons between captured workload cases and actual stand-in replay results.
//! Why:
//!  The tests check expectations,
//!  rejections,
//!  ledger snapshots and normalized invocations through one shared routine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(actual).toEqual(expected);
//! ```

use super::fixture::{
    ExpectedInvocation,
    expected_invocations,
    normalize_fixture_text,
    normalize_value,
};
use super::recorder::InvocationRecorder;
use git_policy_cli_e2e::commit_invariants_observation::ExpectationObservation;
use git_policy_cli_e2e::concurrent_report_ledger::WorkloadLedger;
use git_policy_cli_e2e::concurrent_repository_model::{
    ScenarioRepository,
    path_text,
};
use serde_json::Value;
use std::path::Path;

/// What:
///  Convert one ledger snapshot into the fixture's normalized JSON shape.
/// Why:
///  The comparison checks worktree digests,
///  staged paths,
///  attempts and auxiliaries together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wire = ledger.snapshot();
/// ```
fn snapshot_value(
    ledger: &WorkloadLedger,
    root: &Path,
) -> Value {
    // What: Take an independent copy of the ledger snapshot.
    // Why: The comparisons must not observe later mutations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = ledger.snapshot();
    // ```
    let snapshot = ledger.snapshot();
    // What: Sort worktree entries by repository path.
    // Why: Concurrent writes can insert entries in completion order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = [...snapshot.worktree].sort(([a], [b]) => a.localeCompare(b));
    // ```
    let mut worktree_entries = snapshot.worktree;
    worktree_entries.sort_by(|left, right| return left.0.cmp(&right.0));
    // What: Build the worktree array of path/content pairs.
    // Why: The fixture stores each entry as a two-element array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = entries.map(([path, content]) => [path, content]);
    // ```
    let mut worktree: Vec<Value> = Vec::with_capacity(worktree_entries.len());
    for (path, content) in worktree_entries {
        // What: Serialize one content state to JSON.
        // Why: Captured content states use the tagged absent/present shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = serde_json::to_value(content);
        // ```
        let state: Value =
            serde_json::to_value(&content).expect("a content state serializes");
        worktree.push(Value::Array(vec![Value::String(path), state]));
    }
    // What: Sort staged paths alphabetically.
    // Why: The fixture sorts deliberate staged paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staged = [...snapshot.staged].sort();
    // ```
    let mut staged_paths = snapshot.staged;
    staged_paths.sort();
    let staged: Vec<Value> = staged_paths
        .into_iter()
        .map(Value::String)
        .collect();
    // What: Normalize timing and sort attempts by label and token.
    // Why: Completion order and timing are not part of the oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = snapshot.attempts.map(a => ({ ...a, startedAt: 0, outcome: { ...a.outcome, durationMs: 0 } })).sort(...);
    // ```
    let mut attempts = snapshot.attempts;
    attempts.sort_by(|left, right| {
        return (left.label.as_str(), left.token.as_str())
            .cmp(&(right.label.as_str(), right.token.as_str()));
    });
    let mut attempt_values: Vec<Value> = Vec::with_capacity(attempts.len());
    for mut attempt in attempts {
        attempt.started_at = 0.0;
        attempt.outcome.duration_ms = 0.0;
        attempt_values.push(
            serde_json::to_value(&attempt).expect("a captured attempt serializes"),
        );
    }
    // What: Normalize timing and sort auxiliaries by label.
    // Why: The fixture sorts auxiliary command records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const auxiliaries = snapshot.auxiliaries.map(a => ({ ...a, outcome: { ...a.outcome, durationMs: 0 } })).sort(...);
    // ```
    let mut auxiliaries = snapshot.auxiliaries;
    auxiliaries.sort_by(|left, right| return left.label.cmp(&right.label));
    let mut auxiliary_values: Vec<Value> = Vec::with_capacity(auxiliaries.len());
    for mut auxiliary in auxiliaries {
        auxiliary.outcome.duration_ms = 0.0;
        auxiliary_values.push(
            serde_json::to_value(&auxiliary).expect("a captured auxiliary serializes"),
        );
    }
    // What: Build the snapshot JSON object.
    // Why: Its field names match the committed fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return normalize({ worktree, staged, attempts, auxiliaries });
    // ```
    let mut object = serde_json::Map::new();
    object.insert(String::from("worktree"), Value::Array(worktree));
    object.insert(String::from("staged"), Value::Array(staged));
    object.insert(String::from("attempts"), Value::Array(attempt_values));
    object.insert(
        String::from("auxiliaries"),
        Value::Array(auxiliary_values),
    );
    return normalize_value(&Value::Object(object), root);
}

/// What:
///  Split recorded process specifications into normalized wrapper and real-Git invocations.
/// Why:
///  The fixture stores the two logs separately and sorted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [wrapper, realGit] = splitInvocations(recorder.specifications);
/// ```
fn actual_invocations(
    recorder: &InvocationRecorder,
    repository: &ScenarioRepository,
    root: &Path,
) -> (Vec<ExpectedInvocation>, Vec<ExpectedInvocation>) {
    // What: Build the expected command labels for both logs.
    // Why: Actual commands normalize to the same wrapper name or placeholder path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperCommand = 'git';
    // const realCommand = normalizeFixtureText(pathText(repository.realGit), root);
    // ```
    let wrapper_command: String = String::from("git");
    let real_command: String =
        normalize_fixture_text(path_text(repository.real_git.as_path()).as_str(), root);
    // What: Collect wrapper and real-Git invocations separately.
    // Why: Each compares against its captured fixture list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapper = []; const real = [];
    // ```
    let mut wrapper: Vec<ExpectedInvocation> = Vec::new();
    let mut real: Vec<ExpectedInvocation> = Vec::new();
    for spec in recorder.specifications() {
        // What: Classify the specification by its program path.
        // Why: Wrapper commands use `git` and real commands use the repository path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isWrapper = spec.command === 'git';
        // ```
        let is_wrapper: bool = spec.command.as_os_str() == "git";
        if !is_wrapper {
            // What: Verify the real-Git program matches the repository record.
            // Why: An unexpected command must fail loudly rather than compare remotely.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (spec.command !== repository.realGit) throw new Error(...);
            // ```
            assert_eq!(
                spec.command, repository.real_git,
                "recorded command is the repository real Git program"
            );
        }
        // What: Normalize arguments,
        // directory and complete environment.
        // Why: Placeholders remove roots and object identifiers from both logs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const invocation = normalizeInvocation(spec, root);
        // ```
        let args: Vec<String> = spec
            .args
            .iter()
            .map(|argument| return normalize_fixture_text(argument.as_str(), root))
            .collect();
        let cwd: String =
            normalize_fixture_text(path_text(spec.cwd.as_path()).as_str(), root);
        let mut env: std::collections::BTreeMap<String, String> =
            std::collections::BTreeMap::new();
        for (name, value) in &spec.env {
            env.insert(
                name.clone(),
                normalize_fixture_text(value.as_str(), root),
            );
        }
        let invocation = ExpectedInvocation {
            command: if is_wrapper {
                wrapper_command.clone()
            } else {
                real_command.clone()
            },
            args,
            cwd,
            env,
        };
        if is_wrapper {
            // What: Add the normalized wrapper invocation.
            // Why: It compares against the wrapper log rows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // wrapper.push(invocation);
            // ```
            wrapper.push(invocation);
        } else {
            // What: Add the normalized real-Git invocation.
            // Why: It compares against the real-Git log rows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // real.push(invocation);
            // ```
            real.push(invocation);
        }
    }
    // What: Sort both invocation lists by the shared canonical key.
    // Why: Concurrent and simulated reader order is not significant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // wrapper.sort(byKey); real.sort(byKey);
    // ```
    wrapper.sort_by_key(|item| return item.sort_key());
    real.sort_by_key(|item| return item.sort_key());
    return (wrapper, real);
}

/// What:
///  Compare one captured workload case with the actual replay outcome.
/// Why:
///  All fixture cases share the same expectation,
///  rejection,
///  ledger and invocation checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual.expectations).toEqual(expected.expectations);
/// ```
pub(crate) fn assert_captured_case(
    name: &str,
    case: &Value,
    actual: &Result<Vec<ExpectationObservation>, String>,
    ledger: &WorkloadLedger,
    repository: &ScenarioRepository,
    recorder: &InvocationRecorder,
    root: &Path,
) {
    // What: Read the expected rejection value from the fixture.
    // Why: Rejection cases expect one error message instead of expectations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rejection = case.rejection;
    // ```
    let rejection: &Value = &case["rejection"];
    let expected_expectations: &Value = &case["expectations"];
    if rejection.is_null() {
        // What: Require the workload to succeed and match the expectation list.
        // Why: Successful cases return named expectations in report order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual.ok).toBe(true);
        // ```
        let actual_expectations: &Vec<ExpectationObservation> = match actual {
            Ok(expectations) => expectations,
            Err(message) => {
                panic!("{name} expected success but rejected: {message}");
            }
        };
        // What: Normalize actual expectation detail texts.
        // Why: Invalid test must match the fixture placeholder form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const normalized = actual.map(e => ({ ...e, detail: normalize(e.detail) }));
        // ```
        let mut normalized: Vec<ExpectationObservation> = actual_expectations.clone();
        for expectation in &mut normalized {
            expectation.detail =
                normalize_fixture_text(expectation.detail.as_str(), root);
        }
        // What: Parse expected expectations from the fixture.
        // Why: Typed equality checks every field and order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = serde_json::from_value(expectedExpectations);
        // ```
        let expected: Vec<ExpectationObservation> =
            serde_json::from_value(expected_expectations.clone())
                .expect("captured expectations parse");
        assert_eq!(normalized, expected, "{name} expectations");
    } else {
        // What: Require the workload to reject with the captured message.
        // Why: Rejection paths compare normalized error text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual.error.message).toBe(normalize(rejection.message));
        // ```
        let message: &String = match actual {
            Ok(expectations) => {
                panic!("{name} expected rejection but returned {expectations:?}");
            }
            Err(message) => message,
        };
        let expected_message: &str = rejection["message"]
            .as_str()
            .expect("a captured rejection carries a message");
        assert_eq!(
            normalize_fixture_text(message.as_str(), root),
            expected_message,
            "{name} rejection message"
        );
    }
    // What: Compare the normalized ledger snapshot.
    // Why: It pins worktree writes,
    // staged paths,
    // attempt records and auxiliaries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(snapshotValue(ledger, root)).toEqual(case.ledger);
    // ```
    let actual_ledger: Value = snapshot_value(ledger, root);
    let expected_ledger: Value = normalize_value(&case["ledger"], root);
    assert_eq!(actual_ledger, expected_ledger, "{name} ledger");
    // What: Split and normalize the actual invocations.
    // Why: Process and reader commands compare against captured logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [wrapper, real] = actualInvocations(recorder, repository, root);
    // ```
    let (wrapper_actual, real_actual): (
        Vec<ExpectedInvocation>,
        Vec<ExpectedInvocation>,
    ) = actual_invocations(recorder, repository, root);
    // What: Parse expected wrapper invocations.
    // Why: They compare as sorted normalized records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperExpected = expectedInvocations(case.wrapperInvocations, 'git');
    // ```
    let wrapper_expected: Vec<ExpectedInvocation> =
        expected_invocations(&case["wrapperInvocations"], "git");
    assert_eq!(wrapper_actual, wrapper_expected, "{name} wrapper invocations");
    // What: Parse expected real-Git invocations.
    // Why: They compare against the normalized real-Git command label and rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realExpected = expectedInvocations(case.realGitInvocations, realCommand);
    // ```
    let real_command: String =
        normalize_fixture_text(path_text(repository.real_git.as_path()).as_str(), root);
    let real_expected: Vec<ExpectedInvocation> =
        expected_invocations(&case["realGitInvocations"], real_command.as_str());
    assert_eq!(real_actual, real_expected, "{name} real Git invocations");
}
