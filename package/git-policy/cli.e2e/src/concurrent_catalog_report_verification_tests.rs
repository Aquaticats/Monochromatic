//! What:
//!  Controls for saved report verification against the real catalog.
//! Why:
//!  All three owner seed reports must match catalog metadata,
//!  and every missing,
//!  duplicate or mismatched row must be rejected.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // verify seed-0.json, seed-1.json and seed-4294967295.json
//! ```

use super::{
    SavedCommitReport,
    parse_saved_report,
    verify_catalog_against_report,
};
use crate::concurrent_catalog_scenario_catalog::scenario_catalog;
use crate::concurrent_catalog_scenario_types::ScenarioDefinition;

/// What:
///  Parse one committed report fixture.
/// Why:
///  Tests run the verifier on the durable TypeScript reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseSavedReport(await readFile(path, 'utf8'))
/// ```
fn report(text: &str) -> SavedCommitReport {
    return parse_saved_report(text).expect("a committed report parses");
}

/// What:
///  Check the three owner seed reports for one capture folder.
/// Why:
///  Both the current and preserved pre-repair captures must keep catalog coverage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const report of [seed0, seed1, seed4294967295]) verify(catalog, report);
/// ```
fn verify_seed_triplet(
    catalog: &[ScenarioDefinition],
    reports: [&str; 3],
) {
    let expected_seeds: [f64; 3] = [0.0, 1.0, 4_294_967_295.0];
    for (index, text) in reports.into_iter().enumerate() {
        let parsed: SavedCommitReport = report(text);
        assert_eq!(parsed.seed, expected_seeds[index]);
        verify_catalog_against_report(catalog, &parsed)
            .expect("the saved report matches the catalog");
    }
}

/// What:
///  Check all three current-service owner seed reports.
/// Why:
///  This is the active TypeScript reference for issue 6360.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// verify(catalog, currentServiceReports)
/// ```
#[test]
fn current_service_reports_match_catalog_independent_of_workloads() {
    let catalog: Vec<ScenarioDefinition> = scenario_catalog();
    verify_seed_triplet(
        catalog.as_slice(),
        [
            include_str!("../fixtures/concurrent-commit-suite/current-service/seed-0.json"),
            include_str!("../fixtures/concurrent-commit-suite/current-service/seed-1.json"),
            include_str!(
                "../fixtures/concurrent-commit-suite/current-service/seed-4294967295.json"
            ),
        ],
    );
}

/// What:
///  Check the preserved pre-repair owner seed reports.
/// Why:
///  The original capture keeps the same catalog rows and skip matrix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// verify(catalog, beforeRepairReports)
/// ```
#[test]
fn before_repair_reports_keep_catalog_rows_and_skip_matrix() {
    let catalog: Vec<ScenarioDefinition> = scenario_catalog();
    verify_seed_triplet(
        catalog.as_slice(),
        [
            include_str!("../fixtures/concurrent-commit-suite/before-repair/seed-0.json"),
            include_str!("../fixtures/concurrent-commit-suite/before-repair/seed-1.json"),
            include_str!(
                "../fixtures/concurrent-commit-suite/before-repair/seed-4294967295.json"
            ),
        ],
    );
}

/// What:
///  Check rejection of duplicate and missing scenario rows.
/// Why:
///  A duplicate or omitted row must not pass a count-only comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => verifyCatalogAgainstReport(catalog, duplicated)).toThrow();
/// ```
#[test]
fn rejects_duplicate_missing_unknown_and_reordered_rows() {
    let catalog: Vec<ScenarioDefinition> = scenario_catalog();
    let original: SavedCommitReport =
        report(include_str!("../fixtures/concurrent-commit-suite/current-service/seed-0.json"));
    let mut duplicate: SavedCommitReport = original.clone();
    duplicate.rows.push(original.rows[0].clone());
    let duplicate_error =
        verify_catalog_against_report(catalog.as_slice(), &duplicate)
            .expect_err("a duplicate row is refused");
    assert!(duplicate_error.contains("duplicate scenario row"));
    let mut missing: SavedCommitReport = original.clone();
    let removed = missing.rows.pop().expect("a row is removed");
    let missing_error = verify_catalog_against_report(catalog.as_slice(), &missing)
        .expect_err("a missing row is refused");
    assert!(missing_error.contains("missing scenario"));
    assert!(missing_error.contains(removed.scenario.as_str()));
    let mut unknown: SavedCommitReport = original.clone();
    let last: usize = unknown.rows.len() - 1;
    unknown.rows[last].scenario = String::from("unknown-scenario");
    let unknown_error = verify_catalog_against_report(catalog.as_slice(), &unknown)
        .expect_err("an unknown scenario is refused");
    assert!(unknown_error.contains("outside the catalog"));
    let mut reordered: SavedCommitReport = original.clone();
    reordered.rows.swap(0, 1);
    let order_error = verify_catalog_against_report(catalog.as_slice(), &reordered)
        .expect_err("reordered rows are refused");
    assert!(order_error.contains("row 0 names"));
}

/// What:
///  Check rejection of skip,
///  planted and verdict mismatches.
/// Why:
///  Every report field tied to catalog metadata has a negative control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => verifyCatalogAgainstReport(catalog, mutated)).toThrow();
/// ```
#[test]
fn rejects_skip_planted_and_verdict_mismatches() {
    let catalog: Vec<ScenarioDefinition> = scenario_catalog();
    let original: SavedCommitReport =
        report(include_str!("../fixtures/concurrent-commit-suite/current-service/seed-0.json"));
    let skip_index: usize = original
        .rows
        .iter()
        .position(|row| return row.result == "SKIP")
        .expect("a skipped row exists");
    let mut wrong_reason: SavedCommitReport = original.clone();
    wrong_reason.rows[skip_index].reason = Some(String::from("wrong reason"));
    let reason_error =
        verify_catalog_against_report(catalog.as_slice(), &wrong_reason)
            .expect_err("a wrong skip reason is refused");
    assert!(reason_error.contains("skip reason"));
    let mut ran_skip: SavedCommitReport = original.clone();
    ran_skip.rows[skip_index].result = String::from("PASS");
    let ran_error = verify_catalog_against_report(catalog.as_slice(), &ran_skip)
        .expect_err("a skipped scenario that ran is refused");
    assert!(ran_error.contains("ran although the catalog skips it"));
    let mut skip_workload: SavedCommitReport = original.clone();
    skip_workload.rows[skip_index].workload = Some(String::from("abc"));
    let skip_workload_error =
        verify_catalog_against_report(catalog.as_slice(), &skip_workload)
            .expect_err("a skipped row with a workload is refused");
    assert!(skip_workload_error.contains("skipped with workload"));
    let planted_index: usize = original
        .rows
        .iter()
        .position(|row| return !row.planted.is_empty())
        .expect("a planted row exists");
    let mut planted: SavedCommitReport = original.clone();
    planted.rows[planted_index].planted.pop();
    let planted_error = verify_catalog_against_report(catalog.as_slice(), &planted)
        .expect_err("a wrong planted list is refused");
    assert!(planted_error.contains("planted"));
    let mut unexpected_planted: SavedCommitReport = original.clone();
    let plain_index: usize = original
        .rows
        .iter()
        .position(|row| return row.planted.is_empty())
        .expect("a plain row exists");
    unexpected_planted.rows[plain_index].planted = vec![String::from("x")];
    let unexpected_error =
        verify_catalog_against_report(catalog.as_slice(), &unexpected_planted)
            .expect_err("an unexpected planted list is refused");
    assert!(unexpected_error.contains("planted"));
    let mut unknown_result: SavedCommitReport = original.clone();
    unknown_result.rows[0].result = String::from("MAYBE");
    let result_error = verify_catalog_against_report(catalog.as_slice(), &unknown_result)
        .expect_err("an unknown result word is refused");
    assert!(result_error.contains("unknown result"));
    let mut passing_with_violations: SavedCommitReport = original.clone();
    passing_with_violations.rows[0].violations = vec![String::from("x")];
    let pass_error =
        verify_catalog_against_report(catalog.as_slice(), &passing_with_violations)
            .expect_err("a pass with violations is refused");
    assert!(pass_error.contains("passed with violations"));
    let mut reason_on_run: SavedCommitReport = original.clone();
    let pass_index: usize = original
        .rows
        .iter()
        .position(|row| return row.result == "PASS")
        .expect("a pass row exists");
    reason_on_run.rows[pass_index].reason = Some(String::from("unexpected"));
    let reason_on_run_error = verify_catalog_against_report(catalog.as_slice(), &reason_on_run)
        .expect_err("a reason on a run row is refused");
    assert!(reason_on_run_error.contains("carries a skip reason"));
    let mut no_workload: SavedCommitReport = original.clone();
    no_workload.rows[pass_index].workload = None;
    let workload_error = verify_catalog_against_report(catalog.as_slice(), &no_workload)
        .expect_err("a run row without workload is refused");
    assert!(workload_error.contains("without a workload"));
}

/// What:
///  Check rejection of malformed JSON and duplicate catalogs.
/// Why:
///  Boundary parsing and catalog validation fail before row comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseSavedReport('{')).toBeInstanceOf(Error);
/// ```
#[test]
fn rejects_malformed_report_and_duplicate_catalog() {
    let parse_error = parse_saved_report("{").expect_err("malformed JSON is refused");
    assert!(parse_error.contains("not valid JSON"));
    let mut catalog: Vec<ScenarioDefinition> = scenario_catalog();
    let duplicate: ScenarioDefinition = catalog[0].clone();
    catalog.push(duplicate);
    let original: SavedCommitReport =
        report(include_str!("../fixtures/concurrent-commit-suite/current-service/seed-0.json"));
    let catalog_error = verify_catalog_against_report(catalog.as_slice(), &original)
        .expect_err("a duplicate catalog is refused");
    assert!(catalog_error.contains("duplicate scenario name"));
}
