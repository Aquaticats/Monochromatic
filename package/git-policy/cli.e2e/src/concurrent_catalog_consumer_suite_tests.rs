//! What:
//!  Deterministic suite-consumer controls with a stand-in workload runner.
//! Why:
//!  Filtering,
//!  seed lines,
//!  report lines,
//!  summary and suite failure are checked without real Git or containers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runSuite with an injected workload runtime
//! ```

#[path = "concurrent_catalog_consumer_suite_runner.rs"]
mod runner;

use self::runner::{
    SuiteFake,
    empty_trace,
    environment,
    fake,
    output_lines,
    work_root,
};
use super::block_on;
use crate::commit_shape_trace::CommitShapeTrace;
use crate::concurrent_catalog_consumer::run_concurrent_suite_with_git_version;
use crate::concurrent_report_model::ScenarioStatus;
use crate::concurrent_report_report::{
    format_result,
    summarize,
};
use std::collections::BTreeMap;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// What:
///  Check the successful consumer output,
///  seed lines and mixed pass/skip results.
/// Why:
///  The entry prints wrapper,
///  seed,
///  replay,
///  formatted results,
///  summary and seed again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runSuite()
/// ```
#[test]
fn suite_prints_expected_lines_for_pass_and_skip() {
    let wrapper_line: String = String::from("wrapper=native /opt/native/bin/git (ELF executable)");
    let runner = fake(Ok(wrapper_line.clone()), &[]);
    let env: BTreeMap<String, String> = environment(&[
        ("E2E_SEED", "42"),
        (
            "E2E_SCENARIOS",
            "baseline-amend,replay-unavailable-fails-fast",
        ),
        ("E2E_GIT_VERSIONS", "2.56.1"),
    ]);
    let root = work_root();
    let trace: CommitShapeTrace = empty_trace();
    let mut output: Vec<u8> = Vec::new();
    let outcome = block_on(run_concurrent_suite_with_git_version(
        &runner,
        &env,
        "2.56.1",
        root.path(),
        &trace,
        || panic!("fresh seed is not called for given text"),
        &mut output,
    ))
    .expect("the suite passes");
    assert_eq!(outcome.seed, 42.0);
    assert!(!outcome.generated);
    assert_eq!(outcome.results.len(), 2);
    assert_eq!(outcome.results[0].name, "baseline-amend");
    assert_eq!(outcome.results[0].status, ScenarioStatus::Pass);
    assert_eq!(outcome.results[1].name, "replay-unavailable-fails-fast");
    assert_eq!(outcome.results[1].status, ScenarioStatus::Skip);
    let mut expected_lines: Vec<String> = vec![
        wrapper_line,
        String::from("seed=42"),
        String::from(
            "replay: pants --no-pantsd run //package/git-policy/cli:test.e2e.concurrent.native -- --seed 42",
        ),
    ];
    expected_lines.extend(format_result(&outcome.results[0]));
    expected_lines.extend(format_result(&outcome.results[1]));
    expected_lines.extend(summarize(outcome.results.as_slice()));
    expected_lines.push(String::from("seed=42"));
    assert_eq!(output_lines(output.as_slice()), expected_lines);
}

/// What:
///  Check generated seed reporting and one requested filter.
/// Why:
///  Blank E2E_SEED calls the fresh callback and marks the seed generated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseSeed({ text: '', fresh: () => 7 })
/// ```
#[test]
fn suite_marks_generated_seed_and_counts_fresh_calls() {
    let runner = fake(Ok(String::from("wrapper-line")), &[]);
    let env: BTreeMap<String, String> =
        environment(&[("E2E_SCENARIOS", "replay-unavailable-fails-fast")]);
    let root = work_root();
    let trace: CommitShapeTrace = empty_trace();
    let fresh_calls = AtomicUsize::new(0);
    let mut output: Vec<u8> = Vec::new();
    let outcome = block_on(run_concurrent_suite_with_git_version(
        &runner,
        &env,
        "2.56.1",
        root.path(),
        &trace,
        || {
            fresh_calls.fetch_add(1, Ordering::SeqCst);
            return 7.0;
        },
        &mut output,
    ))
    .expect("the suite passes with a generated seed");
    assert_eq!(fresh_calls.load(Ordering::SeqCst), 1);
    assert_eq!(outcome.seed, 7.0);
    assert!(outcome.generated);
    let lines: Vec<String> = output_lines(output.as_slice());
    assert_eq!(lines[1], "seed=7 (generated)");
    assert!(lines[2].ends_with("--seed 7"));
    assert_eq!(lines[lines.len() - 1], "seed=7");
}

/// What:
///  Check a failed scenario produces the suite failure after printing its report.
/// Why:
///  The consumer prints every line and a summary before returning the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new ConcurrentSuiteError('1 of 1 scenario runs failed; replay with --seed 42')
/// ```
#[test]
fn suite_reports_failure_after_printed_results() {
    let runner = fake(Ok(String::from("wrapper-line")), &["baseline-amend"]);
    let env: BTreeMap<String, String> =
        environment(&[("E2E_SEED", "42"), ("E2E_SCENARIOS", "baseline-amend")]);
    let root = work_root();
    let trace: CommitShapeTrace = empty_trace();
    let mut output: Vec<u8> = Vec::new();
    let error = block_on(run_concurrent_suite_with_git_version(
        &runner,
        &env,
        "2.56.1",
        root.path(),
        &trace,
        || return 0.0,
        &mut output,
    ))
    .expect_err("the suite fails");
    assert_eq!(error, "1 of 1 scenario runs failed; replay with --seed 42");
    let lines: Vec<String> = output_lines(output.as_slice());
    assert!(lines[3].starts_with("FAIL  git 2.56.1 baseline-amend"));
    assert!(lines.contains(&String::from("  baseline fail: 1")));
    assert_eq!(lines[lines.len() - 1], "seed=42");
}

/// What:
///  Check missing and duplicate filters,
///  wrong version filter,
///  bad seed and wrapper failure.
/// Why:
///  Every consumer boundary refusal stops before printing side-effect lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runSuite()).rejects.toThrow()
/// ```
#[test]
fn suite_refuses_bad_filters_seed_and_wrapper() {
    let wrapper_failure = fake(Err(String::from("wrapper not executable")), &[]);
    let ok_wrapper = fake(Ok(String::from("wrapper-line")), &[]);
    let root = work_root();
    let trace: CommitShapeTrace = empty_trace();
    let cases: Vec<(BTreeMap<String, String>, &SuiteFake, &str, &str)> = vec![
        (
            environment(&[("E2E_SCENARIOS", "missing-scenario")]),
            &ok_wrapper,
            "2.56.1",
            "missing scenario",
        ),
        (
            environment(&[("E2E_SCENARIOS", "baseline-amend,baseline-amend")]),
            &ok_wrapper,
            "2.56.1",
            "duplicate scenario name in filter",
        ),
        (
            environment(&[
                ("E2E_SCENARIOS", "baseline-amend"),
                ("E2E_GIT_VERSIONS", "9.9.9"),
            ]),
            &ok_wrapper,
            "2.56.1",
            "no installed Git version",
        ),
        (
            environment(&[("E2E_SEED", "abc")]),
            &ok_wrapper,
            "2.56.1",
            "seed must be a decimal unsigned 32-bit integer",
        ),
        (
            environment(&[("E2E_SCENARIOS", "replay-unavailable-fails-fast")]),
            &wrapper_failure,
            "2.56.1",
            "wrapper not executable",
        ),
    ];
    for (env, runner, version, expected) in cases {
        let mut output: Vec<u8> = Vec::new();
        let error = block_on(run_concurrent_suite_with_git_version(
            runner,
            &env,
            version,
            root.path(),
            &trace,
            || return 0.0,
            &mut output,
        ))
        .expect_err("the invalid boundary is refused");
        assert!(
            error.contains(expected),
            "error {error:?} contains {expected:?}"
        );
        assert!(output.is_empty(), "no report line is written on refusal");
    }
}
