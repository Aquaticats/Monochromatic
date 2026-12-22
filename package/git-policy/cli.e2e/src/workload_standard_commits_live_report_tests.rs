//! What:
//!  Live-report comparisons for the five standard commit workload scenarios.
//! Why:
//!  Existing TypeScript suite reports preserve verdicts,
//!  workload prefixes and attempt exits for the three owner seeds,
//!  and they pin the live behavior this port must reproduce.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare fixtures/workload-standard-commits with concurrent-commit-suite/current-service reports
//! ```

use super::test_support::fixture_support::parse_fixture;
use crate::concurrent_catalog_report_verification::{
    SavedCommitReport,
    SavedReportRow,
    parse_saved_report,
};
use serde_json::Value;
use std::collections::BTreeSet;

/// What:
///  Names of the assigned standard commit workloads.
/// Why:
///  Report comparison covers exactly these five scenario rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASSIGNED = ['baseline-explicit-commit', 'baseline-index-commit', 'baseline-trace-sequential', 'concurrent-disjoint-paths', 'concurrent-trace-replay'];
/// ```
const ASSIGNED: [&str; 5] = [
    "baseline-explicit-commit",
    "baseline-index-commit",
    "baseline-trace-sequential",
    "concurrent-disjoint-paths",
    "concurrent-trace-replay",
];

/// What:
///  Git version shared by the captured corpus and the live reports.
/// Why:
///  The workload digest input labels each scenario with this Git version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_VERSION = '2.56.1';
/// ```
const GIT_VERSION: &str = "2.56.1";

/// What:
///  Characters kept in a printed report workload prefix.
/// Why:
///  The TypeScript report formatter slices the digest to twelve UTF-16 units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKLOAD_PREFIX = 12;
/// ```
const WORKLOAD_PREFIX: usize = 12;

/// What:
///  Parse the three captured current-service reports.
/// Why:
///  The committed reports are the live TypeScript oracle for each owner seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [seed0, seed1, seed4294967295].map(parseSavedReport)
/// ```
fn live_reports() -> [SavedCommitReport; 3] {
    return [
        parse_saved_report(include_str!(
            "../fixtures/concurrent-commit-suite/current-service/seed-0.json"
        ))
        .expect("the seed zero report parses"),
        parse_saved_report(include_str!(
            "../fixtures/concurrent-commit-suite/current-service/seed-1.json"
        ))
        .expect("the seed one report parses"),
        parse_saved_report(include_str!(
            "../fixtures/concurrent-commit-suite/current-service/seed-4294967295.json"
        ))
        .expect("the upper bound seed report parses"),
    ];
}

/// What:
///  Find one report row by scenario name.
/// Why:
///  Each report holds rows in catalog order and this test checks assigned rows by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// report.rows.find(row => row.scenario === name)
/// ```
fn row_named<'a>(
    report: &'a SavedCommitReport,
    name: &str,
) -> &'a SavedReportRow {
    return report
        .rows
        .iter()
        .find(|row| return row.scenario == *name)
        .expect("the assigned scenario row exists in the live report");
}

/// What:
///  Find one fixture workload row by owner seed and scenario name.
/// Why:
///  The reported workload prefix and exit labels are compared with the seeded capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixtureRows.find(row => row.seed === seed && row.name === name)
/// ```
fn fixture_row<'a>(
    rows: &'a [Value],
    seed: f64,
    name: &str,
) -> &'a Value {
    return rows
        .iter()
        .find(|row| {
            return row["seed"].as_f64() == Some(seed)
                && row["name"].as_str() == Some(name);
        })
        .expect("the seeded fixture row exists");
}

/// What:
///  Extract the label part of each report exit word.
/// Why:
///  Report exits are `label=code` words in completion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// exits.map(word => word.slice(0, word.lastIndexOf('=')))
/// ```
fn exit_labels(exits: &[String]) -> BTreeSet<String> {
    // What: Collect labels into a sorted set.
    // Why: Completion order varies between live runs and the captured fixture sorts labels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const labels = new Set();
    // ```
    let mut labels: BTreeSet<String> = BTreeSet::new();
    for word in exits {
        // What: Split at the final equals sign into label and exit code text.
        // Why: Labels may contain equals signs only in unexpected text,
        //  while the code is always the final field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const equals = word.lastIndexOf('=');
        // ```
        let Some(equals) = word.rfind('=') else {
            panic!("report exit word lacks an equals sign: {word}");
        };
        labels.insert(word[..equals].to_owned());
    }
    return labels;
}

/// What:
///  Extract attempt labels from one fixture ledger record.
/// Why:
///  The report's exit label set must match the captured attempts for that seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set(row.ledger.attempts.map(attempt => attempt.label))
/// ```
fn fixture_attempt_labels(row: &Value) -> BTreeSet<String> {
    // What: Build a set from the fixture attempt labels.
    // Why: Labels identify every attempt the report prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const labels = new Set();
    // ```
    let mut labels: BTreeSet<String> = BTreeSet::new();
    for attempt in row["ledger"]["attempts"]
        .as_array()
        .expect("fixture attempts are a list")
    {
        labels.insert(
            attempt["label"]
                .as_str()
                .expect("fixture attempt label is text")
                .to_owned(),
        );
    }
    return labels;
}

/// What:
///  Compare the seeded fixture rows with the live TypeScript reports.
/// Why:
///  The workload digest prefix identifies the same captured paths and attempts,
///  while report exits show live outcomes the predicates must accept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // compare all five scenarios across three seeds
/// ```
#[test]
fn live_reports_match_fixture_prefixes_and_seeded_exits() {
    // What: Parse the captured workload fixture and the three live reports.
    // Why: Both sides are committed durable oracles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(await readFile('workload_runs.json', 'utf8'));
    // ```
    let fixture: Value = parse_fixture(include_str!(
        "../fixtures/workload-standard-commits/workload_runs.json"
    ));
    let rows = fixture["rows"]
        .as_array()
        .expect("workload fixture rows are a list");
    let reports: [SavedCommitReport; 3] = live_reports();
    let seeds: [f64; 3] = [0.0, 1.0, 4_294_967_295.0];
    // What: Visit each owner seed report and each assigned scenario.
    // Why: Every pair is part of the fixed three-seed corpus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [seed, report] of zip(seeds, reports)) { ... }
    // ```
    for (seed, report) in seeds.into_iter().zip(reports.iter()) {
        assert_eq!(report.seed, seed, "report seed");
        for name in ASSIGNED {
            // What: Read the live report row and the captured fixture row.
            // Why: Their workload prefixes and exit labels must agree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const live = rowNamed(report, name);
            // const captured = fixtureRow(rows, seed, name);
            // ```
            let live: &SavedReportRow = row_named(report, name);
            let captured: &Value = fixture_row(rows, seed, name);
            assert_eq!(live.git, GIT_VERSION, "{name} seed {seed} git");
            assert_eq!(live.result, "PASS", "{name} seed {seed} result");
            assert!(
                live.violations.is_empty(),
                "{name} seed {seed} violations"
            );
            // What: Compare the printed twelve-character workload digest prefix.
            // Why: Live runs and seeded captures share attempt labels,
            //  modes,
            //  selected paths and captured path content states.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(captured.workload.slice(0, 12)).toBe(live.workload);
            // ```
            let workload: &str = captured["workload"]
                .as_str()
                .expect("fixture workload digest is text");
            assert_eq!(
                &workload[..WORKLOAD_PREFIX],
                live.workload.as_deref().expect("live row has workload"),
                "{name} seed {seed} workload prefix"
            );
            // What: Compare report exit labels with fixture attempt labels.
            // Why: The seeded fixture fixes which attempts the live report must list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(exitLabels(live.exits)).toEqual(fixtureAttemptLabels(captured));
            // ```
            assert_eq!(
                exit_labels(live.exits.as_slice()),
                fixture_attempt_labels(captured),
                "{name} seed {seed} exit labels"
            );
            // What: Check every non-zero live exit uses an accepted code.
            // Why: Only concurrent trace replay accepts exit 1 outcomes;
            //  any other scenario or exit code must fail its expectation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const word of live.exits) { ... }
            // ```
            for word in &live.exits {
                let equals: usize = word.rfind('=').expect("exit word has equals");
                let code: i32 = word[equals + 1..]
                    .parse()
                    .expect("report exit code is decimal");
                if code != 0 {
                    assert_eq!(
                        name, "concurrent-trace-replay",
                        "{word} on a scenario that requires every exit zero"
                    );
                    assert_eq!(
                        code, 1,
                        "{word} is the only accepted non-zero exit code"
                    );
                }
            }
        }
    }
}
