//! What:
//!  Replay of the committed per-attempt report fixture cases.
//! Why:
//!  Every captured outcome read,
//!  entry read,
//!  count,
//!  name extraction and file copy is compared against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of attemptsFixture.cases) await replay(testCase);
//! ```

/// What:
///  `JsObject` and `JsValue` convert inputs and returned values.
/// Why:
///  Outcome records and entries are JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return parsed;
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
///  The per-attempt report readers and copiers under replay.
/// Why:
///  Each fixture operation calls one production function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as attempts from './campaign-report-attempts.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_report_attempts::{
    copy_mutant_list,
    copy_subdirectory,
    mutant_name_of,
    outcome_entries,
    read_attempt_outcomes,
    succeeded_count,
};
/// What:
///  Input helpers fill root tokens and read string lists.
/// Why:
///  Attempt,
///  composed and pasted paths come from fixture input JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // input.attempt.replaceAll('<root>', root)
/// ```
use super::input_fields::{
    input_string,
    input_string_array,
};
/// What:
///  `convert_serde_json` converts inline JSON input objects for field readers.
/// Why:
///  Outcome record inputs live inside the fixture document rather than a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(JSON.stringify(input.outcomes))
/// ```
use super::json_value_comparison::convert_serde_json;
use super::replay_support::{
    OperationOutcome,
    replay_fixture,
};
/// What:
///  `Path` names the disposable case root.
/// Why:
///  File paths replace their `<root>` token with this directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const root = await mkdtempDisposable(...);
/// ```
use std::path::Path;

/// What:
///  `replay()` runs every committed report-attempt fixture case.
/// Why:
///  The fixture test calls one entry point for this record kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/mutation-records/campaign-report-attempts.json"),
        &[
            ("readAttemptOutcomes", read_outcomes),
            ("outcomeEntries", entries),
            ("succeededCount", success_count),
            ("mutantNameOf", mutant_name),
            ("copySubdirectory", copy_directory),
            ("copyMutantList", copy_list),
        ],
    );
}

/// What:
///  `read_outcomes(input, root)` replays one `readAttemptOutcomes` case.
/// Why:
///  Valid,
///  absent,
///  torn and non-record outcome files are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readAttemptOutcomes(input.attempt);
/// ```
fn read_outcomes(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let attempt = input_string(input, "attempt", root);
    let outcomes = read_attempt_outcomes(&attempt);
    let mut values: Vec<JsValue> = Vec::new();
    for outcome in outcomes {
        values.push(JsValue::object(outcome));
    }
    return OperationOutcome::Value(JsValue::array(values));
}

/// What:
///  `outcome_object(input, root) -> JsObject` reads the inline outcomes record of one case.
/// Why:
///  `outcomeEntries` and `succeededCount` take a parsed outcome record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // input.outcomes
/// ```
fn outcome_object(
    input: &serde_json::Value,
    root: &Path,
) -> JsObject {
    let converted = super::json_value_comparison::substitute_value(
        &convert_serde_json(
            input
                .get("outcomes")
                .expect("outcome input field exists"),
        ),
        &super::json_value_comparison::root_text(root),
    );
    match converted {
        JsValue::Object(object) => {
            return object;
        }
        _other => {
            panic!("fixture outcome input must be a JSON object");
        }
    }
}

/// What:
///  `entries(input, root)` replays one `outcomeEntries` case.
/// Why:
///  List,
///  non-list and absent outcome fields are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // outcomeEntries(input.outcomes);
/// ```
fn entries(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let outcomes = outcome_object(input, root);
    let listed = outcome_entries(&outcomes);
    return OperationOutcome::Value(JsValue::array(listed));
}

/// What:
///  `success_count(input, root)` replays one `succeededCount` case.
/// Why:
///  Numeric,
///  fractional and non-number success fields are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // succeededCount(input.outcomes);
/// ```
fn success_count(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let outcomes = outcome_object(input, root);
    let count = succeeded_count(&outcomes);
    return OperationOutcome::Value(JsValue::number_from_f64(count));
}

/// What:
///  `mutant_name(input, root)` replays one `mutantNameOf` case.
/// Why:
///  Mutant,
///  baseline and malformed entries are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mutantNameOf(input.entry);
/// ```
fn mutant_name(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let entry = super::json_value_comparison::substitute_value(
        &convert_serde_json(input.get("entry").expect("entry input field exists")),
        &super::json_value_comparison::root_text(root),
    );
    let name = mutant_name_of(&entry);
    return OperationOutcome::Value(JsValue::string(&name));
}

/// What:
///  `copy_directory(input, root)` replays one `copySubdirectory` case.
/// Why:
///  Merging,
///  later overwrites,
///  empty creation and destination-file refusal are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // copySubdirectory({ attempts, composed, name });
/// ```
fn copy_directory(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let attempts = input_string_array(input, "attempts", root);
    let composed = input_string(input, "composed", root);
    let name = input_string(input, "name", root);
    match copy_subdirectory(&attempts, &composed, &name) {
        Ok(()) => {
            return OperationOutcome::Value(JsValue::Null);
        }
        Err(error) => {
            return OperationOutcome::Error(error);
        }
    }
}

/// What:
///  `copy_list(input, root)` replays one `copyMutantList` case.
/// Why:
///  First-present selection,
///  torn text and stale entries are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // copyMutantList({ attempts, composed });
/// ```
fn copy_list(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let attempts = input_string_array(input, "attempts", root);
    let composed = input_string(input, "composed", root);
    match copy_mutant_list(&attempts, &composed) {
        Ok(()) => {
            return OperationOutcome::Value(JsValue::Null);
        }
        Err(error) => {
            return OperationOutcome::Error(error);
        }
    }
}
