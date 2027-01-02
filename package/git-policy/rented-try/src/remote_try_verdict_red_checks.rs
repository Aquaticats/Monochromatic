//! What:
//!  The verdict's reading of red format and Clippy package lines.
//! Why:
//!  A red line of a changed package names the package in the verdict's problems,
//!  and the wrapper's own red lines keep the wrapper's message.

/// Import the log report and its step records.
use crate::remote_try_log::{
    LogReport,
    StepRecord,
};
/// Import the wrapper package path a red wrapper line names.
use crate::remote_try_package_checks::WRAPPER_PACKAGE;

/// Whether a step detail names the wrapper crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWrapperDetail = (detail: string) => detail === '' || detail === 'cli' || detail === WRAPPER_PACKAGE;
/// ```
pub(crate) fn is_wrapper_detail(detail: &str) -> bool {
    return detail.is_empty() || detail == "cli" || detail == WRAPPER_PACKAGE;
}

/// Add a problem once to the verdict's list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushProblem(problems: string[], problem: string): void {
///   if (!problems.includes(problem)) problems.push(problem);
/// }
/// ```
pub(crate) fn push_problem(
    problems: &mut Vec<String>,
    problem: String,
) {
    if !problems.contains(&problem) {
        problems.push(problem);
    }
}

/// Whether the wrapper crate's Clippy line is green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasGreenWrapperClippy = (report: LogReport) => report.steps.some((record) => record.name === 'CLIPPY' && isWrapperDetail(record.detail) && record.status === 0);
/// ```
pub(crate) fn has_green_wrapper_clippy(report: &LogReport) -> bool {
    // What: whether one wrapper Clippy record stands.
    // Why:  a red wrapper line and a missing one both leave this false.
    let mut found: bool = false;
    for record in &report.steps {
        if record.name == "CLIPPY"
            && is_wrapper_detail(record.detail.as_str())
            && record.status == 0
        {
            found = true;
        }
    }
    return found;
}

/// Add every red format or Clippy line to the verdict's problems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgeRedChecks(report: LogReport, problems: string[]): void
/// ```
pub(crate) fn judge_red_checks(
    report: &LogReport,
    problems: &mut Vec<String>,
) {
    for record in &report.steps {
        if record.status == 0 {
            continue;
        }
        judge_red_record(record, problems);
    }
}

/// Add one red step record's problem when it is a format or Clippy line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgeRedRecord(record: StepRecord, problems: string[]): void
/// ```
fn judge_red_record(
    record: &StepRecord,
    problems: &mut Vec<String>,
) {
    if record.name == "FMT" {
        if is_wrapper_detail(record.detail.as_str()) {
            push_problem(problems, String::from("rustfmt did not run green"));
            return;
        }
        push_problem(
            problems,
            format!("rustfmt of {} did not run green", record.detail),
        );
        return;
    }
    if record.name == "CLIPPY" {
        if is_wrapper_detail(record.detail.as_str()) {
            push_problem(
                problems,
                String::from("Clippy of the wrapper crate was not green"),
            );
            return;
        }
        push_problem(
            problems,
            format!("Clippy of {} was not green", record.detail),
        );
    }
}
