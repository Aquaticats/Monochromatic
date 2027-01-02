//! The verdict of one log:
//! which steps had to be green for what was asked,
//! which red tests stand beyond the list of always red ones,
//! and which listed tests passed.

/// Import the list of always red tests,
/// the step that was asked for,
/// and how a test name is matched with either.
use crate::remote_try_reds::{
    RedEntry,
    TryStep,
    entry_of,
    matches_filter,
};
/// Import the reading of red package lines.
use crate::remote_try_verdict_red_checks::{
    has_green_wrapper_clippy,
    judge_red_checks,
    push_problem,
};

/// Whether a step status record succeeded.
fn step_is_green(record: &crate::remote_try_log::StepRecord) -> bool {
    return record.status == 0;
}

/// Whether the log holds a step record of one name with a zero status.
fn has_green(
    report: &crate::remote_try_log::LogReport,
    name: &str,
) -> bool {
    return report
        .steps
        .iter()
        .any(|record| return record.name == name && step_is_green(record));
}

/// Whether the log holds a zero-status record of one name and detail.
fn has_green_with_detail(
    report: &crate::remote_try_log::LogReport,
    name: &str,
    detail: &str,
) -> bool {
    return report.steps.iter().any(|record| {
        return record.name == name && record.detail == detail && step_is_green(record);
    });
}

/// Whether a log holds at least `count` zero-status FETCH records.
fn fetches_green(
    report: &crate::remote_try_log::LogReport,
    count: usize,
) -> bool {
    let green: usize = report
        .steps
        .iter()
        .filter(|record| return record.name == "FETCH" && step_is_green(record))
        .count();
    let all: usize = report
        .steps
        .iter()
        .filter(|record| return record.name == "FETCH")
        .count();
    return green >= count && all == green;
}

/// What one parsed log means for the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TryVerdict = { ok: boolean; redsBeyond: string[]; listReds: RedEntry[]; listNowPassing: RedEntry[]; problems: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TryVerdict {
    /// Whether every expected step ran green and no red stood beyond the list.
    pub ok: bool,
    /// Failed tests not in the list.
    pub reds_beyond: Vec<String>,
    /// Failed tests in the list.
    pub list_reds: Vec<RedEntry>,
    /// Listed tests this run exercised and did not fail.
    pub list_now_passing: Vec<RedEntry>,
    /// What failed beyond reds:
    /// a missing step,
    /// a failed step or an unmatched test run.
    pub problems: Vec<String>,
}

/// Judge one log against the step and the red list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdict = try_verdict_of(step, report, entries);
/// ```
pub fn try_verdict_of(
    step: &TryStep,
    report: &crate::remote_try_log::LogReport,
    entries: &[RedEntry],
) -> TryVerdict {
    let mut problems: Vec<String> = Vec::new();
    if !report
        .steps
        .iter()
        .any(|record| return record.name == "END")
    {
        problems.push(String::from(
            "the guest never reached END, so this provider ended before every step",
        ));
    }
    if !has_green(report, "FMT") {
        push_problem(&mut problems, String::from("rustfmt did not run green"));
    }
    judge_red_checks(report, &mut problems);
    let needed_fetches: usize = match step {
        TryStep::Compile | TryStep::Tests(_) | TryStep::ContainerTests(_) => 3,
        TryStep::Siblings | TryStep::Whole => 6,
    };
    if !fetches_green(report, needed_fetches) {
        problems.push(String::from(
            "cargo fetch did not run green for every crate of this step",
        ));
    }
    match step {
        TryStep::Compile => {
            if !has_green_wrapper_clippy(report) {
                push_problem(
                    &mut problems,
                    String::from("Clippy of the wrapper crate was not green"),
                );
            }
        }
        TryStep::Tests(_) => {
            judge_test_run(report, &mut problems);
        }
        TryStep::ContainerTests(_) => {
            judge_container_tests_run(report, &mut problems);
        }
        TryStep::Siblings => {
            for sidecar in ["cli.fuzz", "cli.bench", "cli.mutation"] {
                if !has_green_with_detail(report, "CLIPPY", sidecar) {
                    problems.push(format!("Clippy of {sidecar} was not green"));
                }
            }
            if !has_green_with_detail(report, "TESTS", "cli.fuzz")
                && !report.steps.iter().any(|record| {
                    return record.name == "TESTS"
                        && record.detail.starts_with("cli.fuzz")
                        && record.status == 0;
                })
            {
                problems.push(String::from("the fuzz package tests were not green"));
            }
        }
        TryStep::Whole => {
            judge_test_run(report, &mut problems);
            judge_container_tests_run(report, &mut problems);
            if !has_green_wrapper_clippy(report) {
                push_problem(
                    &mut problems,
                    String::from("Clippy of the wrapper crate was not green"),
                );
            }
            for sidecar in ["cli.fuzz", "cli.bench", "cli.mutation"] {
                if !has_green_with_detail(report, "CLIPPY", sidecar) {
                    push_problem(&mut problems, format!("Clippy of {sidecar} was not green"));
                }
            }
            for crate_name in ["cli.container-tests", "cli.e2e"] {
                if !has_green_with_detail(report, "TYPES", crate_name) {
                    problems.push(format!("type check of {crate_name} was not green"));
                }
            }
            if !report.steps.iter().any(|record| {
                return record.name == "TESTS"
                    && record.detail.starts_with("cli.fuzz")
                    && record.status == 0;
            }) {
                problems.push(String::from("the fuzz package tests were not green"));
            }
        }
    }
    if let Some(problem) = report
        .asked_for_btrfs
        .as_ref()
        .and_then(|asked| return asked.problem())
    {
        problems.push(problem);
    }
    let mut reds_beyond: Vec<String> = Vec::new();
    let mut list_reds: Vec<RedEntry> = Vec::new();
    for red in &report.reds {
        match entry_of(entries, red.as_str()) {
            Some(entry) => list_reds.push(entry.clone()),
            None => reds_beyond.push(red.clone()),
        }
    }
    if !reds_beyond.is_empty() {
        problems.push(format!(
            "{} test(s) were red beyond the bare-machine list",
            reds_beyond.len()
        ));
    }
    let mut list_now_passing: Vec<RedEntry> = Vec::new();
    match step {
        TryStep::Whole | TryStep::Tests(_) => {
            let filters: Option<&[String]> = match step {
                TryStep::Tests(words) => Some(words.as_slice()),
                _other => None,
            };
            for entry in entries {
                let red: bool = report.reds.iter().any(|name| {
                    return entry_of(entries, name.as_str())
                        .is_some_and(|found| return found.name == entry.name);
                });
                let included: bool = match filters {
                    Some(words) => matches_filter(entry.name.as_str(), words),
                    None => true,
                };
                if included && !red && the_wrappers_tests_ran(report) {
                    list_now_passing.push(entry.clone());
                }
            }
        }
        _other => {}
    }
    let ok: bool = problems.is_empty();
    return TryVerdict {
        ok,
        reds_beyond,
        list_reds,
        list_now_passing,
        problems,
    };
}

/// Whether the tests of the wrapper crate itself ran.
///
/// A crate that does not compile ends its test step without one test,
/// and the summary of another package of the same run says nothing about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ran = testsRun > 0 && (testStep.status === 0 || reds.length > 0);
/// ```
fn the_wrappers_tests_ran(report: &crate::remote_try_log::LogReport) -> bool {
    return report.tests_run.is_some_and(|count| return count > 0)
        && report
            .steps
            .iter()
            .find(|record| return record.name == "TESTS")
            .is_some_and(|record| return record.status == 0 || !report.reds.is_empty());
}

/// Add the test-run problems:
/// no tests matched,
/// or a run with failures none of which a red line named.
fn judge_test_run(
    report: &crate::remote_try_log::LogReport,
    problems: &mut Vec<String>,
) {
    match report.tests_run {
        None => problems.push(String::from(
            "the test run printed no Summary line, so no test is known to have run",
        )),
        Some(0) => problems.push(String::from(
            "the test run matched no test, which is an error and not a success",
        )),
        Some(_count) => {}
    }
    let tests_record: Option<&crate::remote_try_log::StepRecord> =
        report.steps.iter().find(|record| {
            return record.name == "TESTS"
                && !record.detail.ends_with("cli.container-tests")
                && !record.detail.ends_with("cli.fuzz");
        });
    let Some(record) = tests_record else {
        problems.push(String::from("the test step did not run"));
        return;
    };
    if record.status != 0 && report.reds.is_empty() {
        problems.push(format!(
            "the test step exited {} and no nextest failure line named a test",
            record.status
        ));
    }
}

/// Add the container-tests run's problems:
/// no summary,
/// no test run,
/// a missing record,
/// or a failed record that named no red test.
fn judge_container_tests_run(
    report: &crate::remote_try_log::LogReport,
    problems: &mut Vec<String>,
) {
    match report.container_tests_run {
        None => problems.push(String::from(
            "the cli.container-tests run printed no Summary line, so no test is known to have run",
        )),
        Some(0) => problems.push(String::from(
            "the cli.container-tests run matched no test, which is an error and not a success",
        )),
        Some(_count) => {}
    }
    let tests_record: Option<&crate::remote_try_log::StepRecord> =
        report.steps.iter().find(|record| {
            return record.name == "TESTS" && record.detail.ends_with("cli.container-tests");
        });
    let Some(record) = tests_record else {
        problems.push(String::from(
            "the cli.container-tests test step did not run",
        ));
        return;
    };
    if record.status != 0 && report.reds.is_empty() {
        problems.push(format!(
            "the cli.container-tests test step exited {} and no nextest failure line named a test",
            record.status
        ));
    }
}
