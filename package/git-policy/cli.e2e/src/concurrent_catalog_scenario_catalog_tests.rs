//! What:
//!  Captured-fixture controls for the real catalog,
//!  validation,
//!  selection and skip matrix.
//! Why:
//!  Catalog metadata and Git constraints must match the TypeScript oracle and saved reports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('SCENARIO_CATALOG'), describe('scenario filter')
//! ```

use super::{
    scenario_catalog,
    select_scenarios,
    validate_scenario_catalog,
};
use crate::concurrent_catalog_scenario_types::{
    ScenarioDefinition,
    ScenarioGitFit,
    scenario_git_fit,
};
use serde_json::Value;

/// What:
///  Read the captured behavior fixture document.
/// Why:
///  It holds the TypeScript filter selection cases and constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile('behavior-cases.json', 'utf8'));
/// ```
fn behavior_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-catalog/behavior-cases.json"
    ))
    .expect("the concurrent catalog behavior fixture is JSON");
}

/// What:
///  Read the captured catalog fixture entries.
/// Why:
///  The fixture pins names,
///  groups,
///  summaries and optional metadata in catalog order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const catalog = JSON.parse(await readFile('catalog.json', 'utf8')).catalog;
/// ```
fn captured_catalog() -> Vec<ScenarioDefinition> {
    let root: Value = serde_json::from_str(include_str!(
        "../fixtures/concurrent-catalog/catalog.json"
    ))
    .expect("the concurrent catalog fixture is JSON");
    return root["catalog"]
        .as_array()
        .expect("catalog entries are a list")
        .iter()
        .map(|entry| {
            return serde_json::from_value(entry.clone())
                .expect("a captured catalog entry parses");
        })
        .collect();
}

/// What:
///  Read the skip matrix fixture rows.
/// Why:
///  Every captured row checks the minimum Git and replay plumbing skip order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = JSON.parse(await readFile('skip-matrix.json', 'utf8')).rows;
/// ```
fn skip_matrix_rows() -> Vec<Value> {
    let root: Value = serde_json::from_str(include_str!(
        "../fixtures/concurrent-catalog/skip-matrix.json"
    ))
    .expect("the concurrent catalog skip matrix is JSON");
    return root["rows"]
        .as_array()
        .expect("skip matrix rows are a list")
        .clone();
}

/// What:
///  Convert a fixture filter list to owned strings.
/// Why:
///  Selection takes borrowed filter slices of owned names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filter = row.filter as string[];
/// ```
fn filter_names(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("filter is a list")
        .iter()
        .map(|name| {
            return name.as_str().expect("a filter name is text").to_owned();
        })
        .collect();
}

/// What:
///  Check the real Rust catalog against the captured TypeScript catalog.
/// Why:
///  Every name,
///  group,
///  summary and optional field must match in catalog order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(SCENARIO_CATALOG).toEqual(captured);
/// ```
#[test]
fn catalog_matches_captured_metadata() {
    let actual: Vec<ScenarioDefinition> = scenario_catalog();
    let expected: Vec<ScenarioDefinition> = captured_catalog();
    assert_eq!(actual, expected);
    validate_scenario_catalog(actual.as_slice()).expect("the real catalog is valid");
}

/// What:
///  Check the selected names for every captured known filter case.
/// Why:
///  Selection keeps catalog order and refuses missing and duplicate names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(select(catalog, filter)).toEqual(row.selected);
/// ```
#[test]
fn selection_matches_captured_known_filters_and_rejects_bad_ones() {
    let root: Value = behavior_fixture();
    let catalog: Vec<ScenarioDefinition> = scenario_catalog();
    let cases: &Vec<Value> = root["consumer"]["scenarioSelection"]
        .as_array()
        .expect("selection cases are a list");
    for test_case in cases {
        let filter: Vec<String> = filter_names(&test_case["filter"]);
        let captured_names: Vec<String> = test_case["selected"]
            .as_array()
            .expect("selected names are a list")
            .iter()
            .map(|name| {
                return name.as_str().expect("selected name is text").to_owned();
            })
            .collect();
        let missing: bool = filter.iter().any(|name| {
            return !catalog
                .iter()
                .any(|entry| return entry.name == *name);
        });
        if missing {
            assert!(
                select_scenarios(catalog.as_slice(), filter.as_slice()).is_err(),
                "missing filter {filter:?} must be refused"
            );
        } else {
            let selected = select_scenarios(catalog.as_slice(), filter.as_slice())
                .expect("known filter selects scenarios");
            let names: Vec<String> = selected
                .iter()
                .map(|entry| return entry.name.clone())
                .collect();
            assert_eq!(names, captured_names, "filter {filter:?}");
        }
    }
    let duplicate_filter: Vec<String> = vec![
        String::from("baseline-amend"),
        String::from("baseline-amend"),
    ];
    let duplicate_error = select_scenarios(catalog.as_slice(), duplicate_filter.as_slice())
        .expect_err("duplicate filter names are refused");
    assert!(duplicate_error.contains("duplicate scenario name in filter"));
}

/// What:
///  Check that duplicate and empty catalogs are rejected.
/// Why:
///  Missing and duplicate scenario checks prevent ambiguous runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => validateScenarioCatalog([])).toThrow();
/// ```
#[test]
fn validation_rejects_empty_and_duplicate_catalogs() {
    let empty_error = validate_scenario_catalog(&[]).expect_err("empty catalog is refused");
    assert!(empty_error.contains("empty"));
    let mut catalog: Vec<ScenarioDefinition> = scenario_catalog();
    let duplicate: ScenarioDefinition = catalog[0].clone();
    catalog.push(duplicate);
    let duplicate_error =
        validate_scenario_catalog(catalog.as_slice()).expect_err("duplicate name is refused");
    assert!(duplicate_error.contains("duplicate scenario name in catalog"));
}

/// What:
///  Check every skip-matrix row against the pure Git fit decision.
/// Why:
///  The saved reports and captured rows must agree on which scenarios skip and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of matrix.rows) expect(scenarioGitFit(...)).toEqual(...);
/// ```
#[test]
fn git_fit_matches_every_skip_matrix_row() {
    let catalog: Vec<ScenarioDefinition> = scenario_catalog();
    let rows: Vec<Value> = skip_matrix_rows();
    for row in rows {
        let scenario_name: &str = row["scenario"]
            .as_str()
            .expect("scenario name is text");
        let git_version: &str = row["git"]
            .as_str()
            .expect("git version is text");
        let definition: &ScenarioDefinition = catalog
            .iter()
            .find(|entry| return entry.name == scenario_name)
            .expect("matrix row names a catalog scenario");
        let fit: ScenarioGitFit = scenario_git_fit(definition, git_version);
        if row["result"].as_str() == Some("skip") {
            let expected_detail: &str = row["skip"]["detail"]
                .as_str()
                .expect("skip detail is text");
            assert_eq!(
                fit,
                ScenarioGitFit::Skipped(expected_detail.to_owned()),
                "{scenario_name} on {git_version}"
            );
        } else {
            assert_eq!(fit, ScenarioGitFit::Runs, "{scenario_name} on {git_version}");
        }
    }
}

/// The independent reference catches a missing entry even when the remaining catalog is valid.
#[test]
fn complete_suite_rejects_a_removed_repeated_or_reassigned_scenario() {
    let mut definitions = super::scenario_catalog();
    super::verify_complete_catalog(&definitions).expect("the full catalog is recognized");
    let last = definitions.pop().expect("the reference has a final scenario");
    let omission = super::verify_complete_catalog(&definitions).expect_err("one row is absent");
    assert!(omission.contains(&last.name), "{omission}");
    definitions.push(last.clone());
    definitions.push(last);
    let repeated = super::verify_complete_catalog(&definitions).expect_err("duplicate endpoint");
    assert!(repeated.contains("duplicate"), "{repeated}");
    let mut extra = definitions.pop().expect("the repeated scenario");
    extra.name.push_str("-unlisted");
    definitions.push(extra.clone());
    let unexpected = super::verify_complete_catalog(&definitions).expect_err("new scenario");
    assert!(unexpected.contains(&extra.name), "{unexpected}");
    definitions.pop();
    definitions.reverse();
    let moved = super::verify_complete_catalog(&definitions).expect_err("wrong order");
    assert!(moved.contains("expected"), "{moved}");
}
