//! What:
//!  Live current-service report comparisons for the captured workloads.
//! Why:
//!  The existing TypeScript suite reports pin the actual run's workload prefix,
//!  exits and planted violations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare captured workload cases with current-service seed reports
//! ```

/// Import the typed workload case reader.
/// What:
///     `WorkloadCase` and `workload_fixture` supply the captured cases.
/// Why:
///     The comparison reads the same oracle as the workload replay tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(readFile(...));
/// ```
use super::workload_editors_and_hooks_fixture::{
    WorkloadCase,
    workload_fixture,
};
/// Import the checker scenario name.
/// What:
///     The positive control row is the only row with planted violations.
/// Why:
///     The comparison checks its exact planted list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'baseline-checker-positive-control'
/// ```
use super::workload_editors_and_hooks_scenario_names::CHECKER_POSITIVE_CONTROL_SCENARIO;
/// Import the saved report model and parser.
/// What:
///     `SavedCommitReport`,
///     `SavedReportRow` and `parse_saved_report` read the committed current-service reports.
/// Why:
///     The live reports are the TypeScript reference for comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/concurrent-commit-suite/current-service/seed-0.json'))
/// ```
use crate::concurrent_catalog_report_verification::{
    SavedCommitReport,
    SavedReportRow,
    parse_saved_report,
};

/// What:
///  Read one committed current-service report by its owner seed.
/// Why:
///  Live comparisons use the existing TypeScript suite reports unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = JSON.parse(readFileSync(`fixtures/concurrent-commit-suite/current-service/seed-${seed}.json`));
/// ```
fn live_report(seed: u32) -> SavedCommitReport {
    let text: &str = match seed {
        0 => include_str!("../fixtures/concurrent-commit-suite/current-service/seed-0.json"),
        1 => include_str!("../fixtures/concurrent-commit-suite/current-service/seed-1.json"),
        4294967295 => {
            include_str!("../fixtures/concurrent-commit-suite/current-service/seed-4294967295.json")
        }
        _ => panic!("unexpected captured seed {seed}"),
    };
    return parse_saved_report(text).expect("the committed current-service report parses as JSON");
}

/// What:
///  Check the workload digest prefix and exit labels of one live report row.
/// Why:
///  The captured workloads must replay the same TypeScript run recorded by the live suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(row.workload).toBe(digest.slice(0, 12));
/// ```
fn check_live_row(
    case: &WorkloadCase,
    row: &SavedReportRow,
) {
    assert_eq!(row.result, "PASS", "{} live report row passes", case.name);
    assert!(
        row.violations.is_empty(),
        "{} live report row has no violations",
        case.name
    );
    let prefix: String = case.workload_digest.chars().take(12).collect();
    assert_eq!(
        row.workload.as_deref(),
        Some(prefix.as_str()),
        "{} live workload prefix",
        case.name
    );
    assert_eq!(
        row.exits.len(),
        case.ledger.attempts.len(),
        "{} live exit count",
        case.name
    );
    for (word, attempt) in row.exits.iter().zip(case.ledger.attempts.iter()) {
        let expected_prefix: String = format!("{}=", attempt.label);
        assert!(
            word.starts_with(expected_prefix.as_str()),
            "{} live exit word {word} names {}",
            case.name,
            attempt.label
        );
        if attempt.killed {
            let killed_word: String = format!("{}=killed", attempt.label);
            let zero_word: String = format!("{}=0", attempt.label);
            let accepted: bool = word == &killed_word || word == &zero_word;
            assert!(
                accepted,
                "{} killed attempt exit {word} is killed or zero",
                case.name
            );
        } else {
            let expected_word: String = format!(
                "{}={}",
                attempt.label,
                crate::seeded_random_number_text::javascript_number_to_string(
                    attempt.outcome.exit_code
                )
            );
            assert_eq!(word, &expected_word, "{} live exit word", case.name);
        }
    }
    if case.input.scenario == CHECKER_POSITIVE_CONTROL_SCENARIO {
        assert_eq!(
            row.planted,
            vec![
                String::from("index-no-revert"),
                String::from("landed-bytes"),
                String::from("no-leftovers"),
                String::from("remote-contains"),
                String::from("worktree-preserved"),
            ],
            "{} planted violations",
            case.name
        );
    }
    assert_eq!(
        row.git, case.input.git_version,
        "{} live Git version",
        case.name
    );
}

/// What:
///  Compare every captured success workload with its live TypeScript report row.
/// Why:
///  The committed current-service rows pin the actual run's workload prefix and exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of successCases) checkLiveRow(c, row);
/// ```
#[test]
fn live_service_report_rows_match_captured_workloads() {
    let fixture = workload_fixture();
    let mut compared: usize = 0;
    for case in &fixture.cases {
        if !case.name.contains("-success-seed-") {
            continue;
        }
        let report: SavedCommitReport = live_report(case.input.seed);
        let row: &SavedReportRow = report
            .rows
            .iter()
            .find(|row| return row.scenario == case.input.scenario)
            .unwrap_or_else(|| panic!("{} live row exists", case.name));
        check_live_row(case, row);
        compared += 1;
    }
    assert_eq!(compared, 15, "five scenarios on three seeds");
}
