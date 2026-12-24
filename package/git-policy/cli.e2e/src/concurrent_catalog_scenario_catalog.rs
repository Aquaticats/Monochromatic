//! What:
//!  The real concurrent scenario catalog and its filter selection rules.
//! Why:
//!  Names,
//!  groups,
//!  summaries,
//!  minimum Git releases and replay plumbing dependencies are committed data,
//!  independent of workload dispatch and repository setup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { SCENARIO_CATALOG } from './scenario-catalog-fixture.ts';
//! ```

/// Import the catalog entry and family types.
/// What:
///     `ScenarioDefinition` carries one entry's metadata,
///     and `ScenarioGroup` names its family.
/// Why:
///     The catalog builds the same typed entries the runner and report consume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioDefinition } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::ScenarioDefinition;
/// Import the scenario family enum used by catalog rows.
/// What:
///     `ScenarioGroup` has baseline and concurrency variants.
/// Why:
///     Each row states its family directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioGroup = 'baseline' | 'concurrency';
/// ```
use crate::concurrent_report_model::ScenarioGroup;

/// What:
///  The shape of one row,
///  in the file that `#[path]` names.
/// Why:
///  Both row files and this file read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CatalogRow } from './concurrent_catalog_scenario_row.ts';
/// ```
#[path = "concurrent_catalog_scenario_row.rs"]
mod row;

/// The rows of the baseline family.
#[path = "concurrent_catalog_scenario_rows_baseline.rs"]
mod baseline_rows;

/// The rows of the concurrency family.
#[path = "concurrent_catalog_scenario_rows_concurrency.rs"]
mod concurrency_rows;

/// Import the baseline rows,
/// which come first in report order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BASELINE_ROWS } from './concurrent_catalog_scenario_rows_baseline.ts';
/// ```
use baseline_rows::BASELINE_ROWS;
/// Import the concurrency rows,
/// which follow them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONCURRENCY_ROWS } from './concurrent_catalog_scenario_rows_concurrency.ts';
/// ```
use concurrency_rows::CONCURRENCY_ROWS;
/// Import the row shape the conversion reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CatalogRow } from './concurrent_catalog_scenario_row.ts';
/// ```
use row::CatalogRow;

/// The checked-in reference is independent of both runtime dispatchers.
/// A count alone cannot detect a swap between groups or a repeated name.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ExpectedEntry {
    /// The scenario's unique name as the checked-in reference catalog spells it,
    /// so a renamed or missing scenario is caught.
    name: String,
    /// The scenario family the checked-in reference catalog puts that name in,
    /// so a swap between two groups is caught even when the name is still present.
    group: ScenarioGroup,
}

/// Compare the entire catalog before narrowing to the caller's version and name filters.
/// Removing or reordering a scenario cannot turn a full run green.
pub fn verify_complete_catalog(catalog: &[ScenarioDefinition]) -> Result<(), String> {
    validate_scenario_catalog(catalog)?;
    let saved: Vec<ExpectedEntry> = serde_json::from_str(include_str!(
        "../fixtures/concurrent-commit-suite/current-service/catalog.json"
    ))
    .map_err(|error| return format!("cannot read the reference scenario names: {error}"))?;
    for (index, expected) in saved.iter().enumerate() {
        let Some(actual) = catalog.get(index) else {
            return Err(format!("concurrent catalog is missing {}", expected.name));
        };
        if actual.name != expected.name || actual.group != expected.group {
            return Err(format!(
                "concurrent catalog expected {} ({:?}) at position {}, found {} ({:?})",
                expected.name,
                expected.group,
                index + 1,
                actual.name,
                actual.group,
            ));
        }
    }
    if let Some(extra) = catalog.get(saved.len()) {
        return Err(format!("unlisted concurrent scenario {}", extra.name));
    }
    return Ok(());
}

/// What:
///  Convert one static row into an owned catalog entry.
/// Why:
///  Callers filter and clone definitions without borrowing static row storage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function definitionFromRow(row): ScenarioDefinition { return { ...row }; }
/// ```
fn definition_from_row(row: &CatalogRow) -> ScenarioDefinition {
    return ScenarioDefinition {
        name: row.name.to_owned(),
        group: row.group,
        summary: row.summary.to_owned(),
        minimum_git: row.minimum_git.map(str::to_owned),
        replay_plumbing: row.replay_plumbing,
        expected_violations: row.expected_violations.map(|names| {
            return names.iter().map(|name| return (*name).to_owned()).collect();
        }),
    };
}

/// What:
///  Return the complete concurrent scenario catalog in report order.
/// Why:
///  The consumer and report verification share one real catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SCENARIO_CATALOG
/// ```
pub fn scenario_catalog() -> Vec<ScenarioDefinition> {
    let mut catalog: Vec<ScenarioDefinition> = Vec::new();
    // What: `iter().chain(...)` walks the baseline rows and then the concurrency rows as one sequence.
    // Why: the report order is the two families one after the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of [...BASELINE_ROWS, ...CONCURRENCY_ROWS])
    // ```
    for row in BASELINE_ROWS.iter().chain(CONCURRENCY_ROWS.iter()) {
        catalog.push(definition_from_row(row));
    }
    return catalog;
}

/// What:
///  Reject an empty catalog or duplicate scenario names.
/// Why:
///  Duplicate names make filtering ambiguous and hide missing scenarios.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateScenarioCatalog(catalog) { ... }
/// ```
pub fn validate_scenario_catalog(catalog: &[ScenarioDefinition]) -> Result<(), String> {
    if catalog.is_empty() {
        return Err(String::from("scenario catalog is empty"));
    }
    let mut seen: Vec<&str> = Vec::new();
    for definition in catalog {
        if seen.contains(&definition.name.as_str()) {
            return Err(format!(
                "duplicate scenario name in catalog: {}",
                definition.name
            ));
        }
        seen.push(definition.name.as_str());
    }
    return Ok(());
}

/// What:
///  Select catalog entries named by a scenario name filter.
/// Why:
///  Empty filter selects every scenario,
///  missing names and duplicates are refused instead of running nothing vacuously.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SCENARIO_CATALOG.filter(d => filter.length === 0 || filter.includes(d.name))
/// ```
pub fn select_scenarios(
    catalog: &[ScenarioDefinition],
    filter: &[String],
) -> Result<Vec<ScenarioDefinition>, String> {
    validate_scenario_catalog(catalog)?;
    if filter.is_empty() {
        return Ok(catalog.to_vec());
    }
    let mut seen_filter: Vec<&str> = Vec::new();
    for name in filter {
        if seen_filter.contains(&name.as_str()) {
            return Err(format!("duplicate scenario name in filter: {name}"));
        }
        seen_filter.push(name.as_str());
        let present: bool = catalog
            .iter()
            .any(|definition| return definition.name == *name);
        if !present {
            return Err(format!("scenario filter names a missing scenario: {name}"));
        }
    }
    let mut selected: Vec<ScenarioDefinition> = Vec::new();
    for definition in catalog {
        if filter.contains(&definition.name) {
            selected.push(definition.clone());
        }
    }
    if selected.is_empty() {
        return Err(String::from("scenario filter selects no scenarios"));
    }
    return Ok(selected);
}

/// What:
///  Unit controls for catalog metadata,
///  validation and filter selection.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_catalog_scenario_catalog_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_catalog_scenario_catalog_tests.rs"]
mod tests;
