//! What:
//!  Verification of the committed concurrent catalog against saved seed reports.
//! Why:
//!  Names,
//!  order,
//!  skip reasons and planted violations must match the saved TypeScript reports
//!  without dispatching any workload.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare SCENARIO_CATALOG with fixture/concurrent-commit-suite/seed-*.json
//! ```

/// Import the catalog entry and Git fit decision.
/// What:
///     `ScenarioDefinition` carries catalog metadata,
///     and `scenario_git_fit` decides skip or run on one Git release.
/// Why:
///     Saved report rows are checked against the real catalog metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioDefinition } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    ScenarioDefinition,
    ScenarioGitFit,
    scenario_git_fit,
};
/// Import catalog validation.
/// What:
///     `validate_scenario_catalog` rejects empty and duplicate catalogs.
/// Why:
///     A report cannot be checked against an ambiguous catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // validate catalog before comparison
/// ```
use crate::concurrent_catalog_scenario_catalog::validate_scenario_catalog;
/// Import serde deserialization for saved reports.
/// What:
///     `Deserialize` maps saved JSON field names to typed rows.
/// Why:
///     Tests compare catalog facts against the committed reports as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::Deserialize;

/// What:
///  One scenario row of a saved TypeScript report.
/// Why:
///  The report records verdict,
///  workload prefix,
///  attempt exits,
///  violation names,
///  skip reason,
///  error and planted control names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SavedReportRow = { scenario; git; result; workload?; exits; violations; reason?; error?; planted? };
/// ```
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedReportRow {
    /// Scenario name.
    pub scenario: String,
    /// Git release that ran the scenario.
    pub git: String,
    /// Report status word.
    pub result: String,
    /// Workload digest prefix,
    /// absent for skipped rows.
    #[serde(default)]
    pub workload: Option<String>,
    /// Attempt exit words in report order.
    #[serde(default)]
    pub exits: Vec<String>,
    /// Violated invariant names in report order.
    #[serde(default)]
    pub violations: Vec<String>,
    /// Skip reason for skipped rows.
    #[serde(default)]
    pub reason: Option<String>,
    /// Harness error sentence for error rows.
    #[serde(default)]
    pub error: Option<String>,
    /// Planted positive-control names for tamper scenarios.
    #[serde(default)]
    pub planted: Vec<String>,
}

/// What:
///  One saved seed report.
/// Why:
///  The seed and every scenario row are preserved from the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SavedReport = { seed: number; rows: readonly SavedReportRow[] };
/// ```
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedCommitReport {
    /// Owner seed used for the run.
    pub seed: f64,
    /// Scenario rows in catalog order.
    pub rows: Vec<SavedReportRow>,
}

/// What:
///  Parse one saved report JSON document.
/// Why:
///  Tests and callers read committed reports through one boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as SavedReport
/// ```
pub fn parse_saved_report(text: &str) -> Result<SavedCommitReport, String> {
    return serde_json::from_str(text)
        .map_err(|error| return format!("saved report is not valid JSON: {error}"));
}

/// What:
///  Reject duplicate,
///  unknown,
///  missing or reordered scenario rows.
/// Why:
///  A report with missing or duplicate scenarios cannot prove catalog coverage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validateReportRows(catalog, report.rows)
/// ```
fn validate_report_rows(
    catalog: &[ScenarioDefinition],
    rows: &[SavedReportRow],
) -> Result<(), String> {
    let mut seen: Vec<&str> = Vec::new();
    for row in rows {
        if seen.contains(&row.scenario.as_str()) {
            return Err(format!(
                "duplicate scenario row in saved report: {}",
                row.scenario
            ));
        }
        seen.push(row.scenario.as_str());
        if !catalog
            .iter()
            .any(|entry| return entry.name == row.scenario)
        {
            return Err(format!(
                "saved report names a scenario outside the catalog: {}",
                row.scenario
            ));
        }
    }
    for entry in catalog {
        if !seen.contains(&entry.name.as_str()) {
            return Err(format!(
                "saved report is missing scenario {}",
                entry.name
            ));
        }
    }
    for (index, entry) in catalog.iter().enumerate() {
        if rows[index].scenario != entry.name {
            return Err(format!(
                "saved report row {index} names {} but catalog names {}",
                rows[index].scenario, entry.name
            ));
        }
    }
    return Ok(());
}

/// What:
///  Check planted and verdict fields of one report row.
/// Why:
///  Positive controls must plant exactly the catalog's expected violations,
///  and pass or skip rows must report no violations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validateRowOutcome(definition, row)
/// ```
fn validate_row_outcome(
    definition: &ScenarioDefinition,
    row: &SavedReportRow,
) -> Result<(), String> {
    let accepted_result: bool = matches!(row.result.as_str(), "PASS" | "FAIL" | "SKIP" | "ERROR");
    if !accepted_result {
        return Err(format!(
            "saved report row {} has unknown result {}",
            row.scenario, row.result
        ));
    }
    let expected_planted: &[String] = definition
        .expected_violations
        .as_deref()
        .unwrap_or(&[]);
    if row.planted != expected_planted {
        return Err(format!(
            "saved report row {} planted {:?}, expected {:?}",
            row.scenario, row.planted, expected_planted
        ));
    }
    if row.result == "PASS" && !row.violations.is_empty() {
        return Err(format!(
            "saved report row {} passed with violations {:?}",
            row.scenario, row.violations
        ));
    }
    return Ok(());
}

/// What:
///  Check skip facts and workload presence of one report row.
/// Why:
///  Skip rows must match the catalog's Git constraints and carry no workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validateRowSkip(definition, row)
/// ```
fn validate_row_skip(
    definition: &ScenarioDefinition,
    row: &SavedReportRow,
) -> Result<(), String> {
    let fit: ScenarioGitFit = scenario_git_fit(definition, row.git.as_str());
    if row.result == "SKIP" {
        let ScenarioGitFit::Skipped(expected_reason) = fit else {
            return Err(format!(
                "saved report row {} skipped although the catalog allows Git {}",
                row.scenario, row.git
            ));
        };
        if row.reason.as_deref() != Some(expected_reason.as_str()) {
            return Err(format!(
                "saved report row {} skip reason {:?}, expected {expected_reason:?}",
                row.scenario, row.reason
            ));
        }
        if row.workload.is_some() || !row.exits.is_empty() || !row.violations.is_empty() {
            return Err(format!(
                "saved report row {} skipped with workload, exits or violations",
                row.scenario
            ));
        }
        return Ok(());
    }
    if let ScenarioGitFit::Skipped(reason) = fit {
        return Err(format!(
            "saved report row {} ran although the catalog skips it: {reason}",
            row.scenario
        ));
    }
    if row.reason.is_some() {
        return Err(format!(
            "saved report row {} carries a skip reason but ran",
            row.scenario
        ));
    }
    if row.workload.is_none() {
        return Err(format!(
            "saved report row {} ran without a workload digest",
            row.scenario
        ));
    }
    return Ok(());
}

/// What:
///  Verify one saved report against the complete catalog.
/// Why:
///  Missing,
///  duplicate,
///  reordered or skip-mismatched rows are rejected independently of workloads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// verifyCatalogAgainstReport(catalog, report)
/// ```
pub fn verify_catalog_against_report(
    catalog: &[ScenarioDefinition],
    report: &SavedCommitReport,
) -> Result<(), String> {
    validate_scenario_catalog(catalog)?;
    validate_report_rows(catalog, report.rows.as_slice())?;
    for (definition, row) in catalog.iter().zip(report.rows.iter()) {
        validate_row_outcome(definition, row)?;
        validate_row_skip(definition, row)?;
    }
    return Ok(());
}

/// What:
///  Unit controls for saved report verification and its rejections.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_catalog_report_verification_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_catalog_report_verification_tests.rs"]
mod tests;
