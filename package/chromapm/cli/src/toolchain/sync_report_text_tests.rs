//! Unit tests of the report `install` prints:
//! the prose lines a person reads,
//! and the machine-readable JSON line that names the rows a run could not install.

use super::sync::SyncReport;
use super::sync_report_text::format_sync_report;

/// The tool id of the row whose install failed.
const FAILED_ID: &str = "github:openinterpreter/openinterpreter";

/// Why the row failed,
/// with the line break a real install failure carries.
const FAILED_REASON: &str = "bin install (i) failed: link found where a program was\nsecond line";

/// The tool id of a row the same run installed.
const INSTALLED_ID: &str = "alpha";

/// What:
///     One `SyncReport` whose failed list holds one row and whose installed list holds another.
/// Why:
///     The JSON line must name only the failed rows,
///     so the report needs a successful row beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = { installed: [INSTALLED_ID], failed: [[FAILED_ID, FAILED_REASON]] };
/// ```
fn report_with_one_failure() -> SyncReport {
    // What: the sync report with one installed row and one failed row.
    // Why: the JSON line answers for the failed rows alone.
    // In TS: `const report: SyncReport = { installed: [INSTALLED_ID], failed: [[FAILED_ID, FAILED_REASON]] };`
    let mut report: SyncReport = SyncReport::default();
    report.installed.push(String::from(INSTALLED_ID));
    report
        .failed
        .push((String::from(FAILED_ID), String::from(FAILED_REASON)));
    return report;
}

/// What:
///     `format_sync_report` ends a report with failures in one JSON object line naming each failed id and its reason.
/// Why:
///     The daily update reads which rows failed from a program-readable answer instead of parsing prose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const last = formatSyncReport(report).trimEnd().split('\n').at(-1);
/// expect(JSON.parse(last).chromapmInstall.failed).toEqual([{ id: FAILED_ID, reason: FAILED_REASON }]);
/// ```
#[test]
fn a_report_with_failed_rows_ends_with_a_json_line_naming_each_failed_tool_and_its_reason() {
    // What: the whole report text.
    // Why: its last line is the machine-readable answer.
    // In TS: `const text = formatSyncReport(report);`
    let text: String = format_sync_report(&report_with_one_failure());
    // What: the report's last non-empty line.
    // Why: the JSON object stands at the very end so a caller reads it without scanning prose.
    // In TS: `const last = text.trimEnd().split('\n').at(-1) ?? '';`
    let last: &str = text
        .trim_end()
        .lines()
        .last()
        .expect("the report has a last line");
    // What: the last line parsed as JSON.
    // Why: a caller reads fields from it rather than from the words around it.
    // In TS: `const parsed = JSON.parse(last);`
    let parsed: serde_json::Value = serde_json::from_str(last)
        .expect("the report's last line is a JSON object");
    // What: the failed rows the JSON object names.
    // Why: the daily update restores exactly these lock rows.
    // In TS: `const failed = parsed.chromapmInstall.failed;`
    let failed: &serde_json::Value = &parsed["chromapmInstall"]["failed"];
    assert_eq!(failed[0]["id"], FAILED_ID);
    assert_eq!(failed[0]["reason"], FAILED_REASON);
    assert_eq!(failed.as_array().map(Vec::len), Some(1));
}

/// What:
///     `format_sync_report` prints no JSON line when every row installed or stayed unchanged.
/// Why:
///     A successful install keeps its report free of a machine-readable line nothing has to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(formatSyncReport({ installed: [INSTALLED_ID] }).trimEnd().split('\n').some((line) => line.startsWith('{'))).toBe(false);
/// ```
#[test]
fn a_report_without_failed_rows_prints_no_json_line() {
    // What: a report with one installed row and no failure.
    // Why: a clean run must keep its prose report alone.
    // In TS: `const report = { installed: [INSTALLED_ID], failed: [] };`
    let mut report: SyncReport = SyncReport::default();
    report.installed.push(String::from(INSTALLED_ID));
    // What: the report's text.
    // Why: the test looks for any JSON object line in it.
    // In TS: `const text = formatSyncReport(report);`
    let text: String = format_sync_report(&report);
    assert!(
        !text.lines().any(|line| return line.starts_with('{')),
        "a clean report holds no JSON line: {text}"
    );
}
