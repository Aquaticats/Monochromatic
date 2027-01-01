//! What:
//!  Replay of the committed campaign report fixture cases.
//! Why:
//!  Every captured overlay,
//!  plan count,
//!  cumulative status and composed report is compared against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of reportFixture.cases) await replay(testCase);
//! ```

/// What:
///  Input helpers read scored records,
///  path strings and fill the case root.
/// Why:
///  Report cases carry scored records and evidence paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // input.evidence.replaceAll('<root>', root)
/// ```
use super::input_fields::{
    input_scored_names,
    input_string,
    number_list_value,
    replace_root,
    scored_names_value,
};
/// What:
///  `OperationOutcome` and `replay_fixture` drive cases and compare outcomes.
/// Why:
///  Every report case shares setup,
///  result,
///  error and filesystem comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(reportFixture, operations);
/// ```
use super::replay_support::{
    OperationOutcome,
    replay_fixture,
};
/// What:
///  `JsValue` builds returned JSON values for comparison.
/// Why:
///  Report operations return lists,
///  numbers and scored-name records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return names;
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
/// What:
///  The report functions under replay.
/// Why:
///  Each fixture operation calls one production function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as report from './campaign-report.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_report::{
    compose_report,
    cumulative_status,
    overlay_scored_names,
    planned_mutant_count,
};
/// What:
///  `Path` names the disposable case root.
/// Why:
///  Evidence paths replace their `<root>` token with this directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const root = await mkdtempDisposable(...);
/// ```
use std::path::Path;

/// What:
///  `replay()` runs every committed report fixture case.
/// Why:
///  The fixture test calls one entry point for this record kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/mutation-records/campaign-report.json"),
        &[
            ("overlayScoredNames", overlay),
            ("plannedMutantCount", planned),
            ("cumulativeStatus", status),
            ("composeReport", compose),
        ],
    );
}

/// What:
///  `overlay(input, root)` replays one `overlayScoredNames` case.
/// Why:
///  Replacement,
///  cross-outcome moves and deduplication are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // overlayScoredNames({ earlier, later });
/// ```
fn overlay(
    input: &serde_json::Value,
    _root: &Path,
) -> OperationOutcome {
    let earlier = input_scored_names(input, "earlier");
    let later = input_scored_names(input, "later");
    let overlaid = overlay_scored_names(&earlier, &later);
    return OperationOutcome::Value(scored_names_value(&overlaid));
}

/// What:
///  `planned(input, root)` replays one `plannedMutantCount` case.
/// Why:
///  List length,
///  non-list and torn plan files are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // plannedMutantCount(input.evidence);
/// ```
fn planned(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let evidence = input_string(input, "evidence", root);
    let value = match planned_mutant_count(&evidence) {
        Some(count) => {
            let counts: [usize; 1] = [count];
            number_list_value(&counts)
        }
        None => JsValue::array(Vec::new()),
    };
    return OperationOutcome::Value(value);
}

/// What:
///  `status(input, root)` replays one `cumulativeStatus` case.
/// Why:
///  Timeout,
///  missed and non-finishing statuses are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cumulativeStatus({ attemptStatus, names });
/// ```
fn status(
    input: &serde_json::Value,
    _root: &Path,
) -> OperationOutcome {
    let attempt_status = input
        .get("attemptStatus")
        .and_then(serde_json::Value::as_i64)
        .expect("status input holds a number");
    let scored = input_scored_names(input, "names");
    let result = cumulative_status(attempt_status as i32, &scored);
    return OperationOutcome::Value(JsValue::number_from_integer(i64::from(result)));
}

/// What:
///  `compose(input, root)` replays one `composeReport` case.
/// Why:
///  Composed lists,
///  outcomes,
///  key order,
///  copied files and refusals are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // composeReport({ evidence, earlier });
/// ```
fn compose(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let evidence = input_string(input, "evidence", root);
    let earlier = input
        .get("earlier")
        .and_then(serde_json::Value::as_str)
        .map(|text| return replace_root(text, root));
    match compose_report(&evidence, earlier.as_deref()) {
        Ok(names) => {
            return OperationOutcome::Value(scored_names_value(&names));
        }
        Err(error) => {
            return OperationOutcome::Error(error);
        }
    }
}
