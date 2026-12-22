//! One planted guard-removal result and the ordered JSON value of a results list.
//!
//! What:
//!  `PlantedControlResult` carries the five control fields and what its container observed.
//! Why:
//!  The results file records every result in the captured field order with optional status and build failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls.ts: PlantedControlResult
//! ```

/// Import the control record whose fields each result repeats.
///
/// What:
///     `PlantedControl` owns name,
///     file,
///     from,
///     to and failing.
///     Its sibling copying five loose strings would lose the shared record shape.
/// Why:
///     each result owns its control so the results file prints it after a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlantedControl } from './native-planted-controls.ts';
/// ```
use crate::planted_evidence_record::PlantedControl;
/// Import the ordered JSON object type.
///
/// What:
///     `JsObject` stores inserted keys in order.
///     Its sibling `serde_json::Map` sorts keys and would change the captured bytes.
/// Why:
///     the results file must keep name,
///     file,
///     from,
///     to,
///     failing,
///     status,
///     noticed,
///     buildFailure order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const object = new Map<string, unknown>();
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsObject;
/// Import the ordered JSON value type.
///
/// What:
///     `JsValue` builds arrays,
///     strings,
///     booleans and whole numbers.
///     Its sibling `serde_json::Value` would sort object keys when serialized.
/// Why:
///     result construction uses the shared JavaScript-compatible JSON model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsValue = string | number | boolean | JsValue[] | JsObject;
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;

/// One planted control paired with what its container observed.
///
/// What:
///     `PlantedControlResult` owns the control,
///     optional exit status,
///     noticed verdict and optional build failure detail.
///     Its siblings are the control alone (would lose observations) and a flat tuple (would hide field roles).
/// Why:
///     the runner returns it and the results file serializes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlResult = PlantedControl & {
///   readonly status?: number;
///   readonly noticed: boolean;
///   readonly buildFailure?: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantedControlResult {
    /// The planted control this result belongs to.
    pub control: PlantedControl,
    /// Container exit status,
    /// absent when a signal ended the run.
    pub status: Option<i32>,
    /// Whether the named test failed or timed out.
    pub noticed: bool,
    /// Compiler error detail when the planted source did not compile.
    pub build_failure: Option<String>,
}

/// Build the captured JSON object of one result.
///
/// What:
///     `result_json_value` inserts the control fields,
///     optional status,
///     noticed flag and optional build failure in insertion order.
///     Its sibling a derived serializer would get the spread order from field declarations only.
/// Why:
///     `JSON.stringify` writes the same keys in this order for every result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// {
///   ...control,
///   ...(status === undefined ? {} : { status }),
///   noticed,
///   ...(buildFailure === undefined ? {} : { buildFailure }),
/// }
/// ```
pub fn result_json_value(result: &PlantedControlResult) -> JsValue {
    // What: `object` holds the result members in JavaScript spread order.
    // Why:  The results file bytes depend on this insertion order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object = {};
    // ```
    let mut object: JsObject = JsObject::new();
    // What: Insert the five fields of the spread control in their declared order.
    // Why:  The control fields precede status and the observations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // object.name = control.name; object.file = control.file; ...
    // ```
    object.set(
        "name".to_string(),
        JsValue::string(result.control.name.as_str()),
    );
    object.set(
        "file".to_string(),
        JsValue::string(result.control.file.as_str()),
    );
    object.set(
        "from".to_string(),
        JsValue::string(result.control.from.as_str()),
    );
    object.set(
        "to".to_string(),
        JsValue::string(result.control.to.as_str()),
    );
    object.set(
        "failing".to_string(),
        JsValue::string(result.control.failing.as_str()),
    );
    // What: Add `status` only when the run exited with a status number.
    // Why:  A signal-ended run omits the key instead of storing null.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result.status !== undefined) object.status = result.status;
    // ```
    if let Some(status) = result.status {
        object.set(
            "status".to_string(),
            JsValue::number_from_integer(i64::from(status)),
        );
    }
    // What: Add the boolean `noticed` after any status.
    // Why:  The campaign reads this flag for its failure list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // object.noticed = result.noticed;
    // ```
    object.set("noticed".to_string(), JsValue::Bool(result.noticed));
    // What: Add `buildFailure` only when the source did not compile.
    // Why:  A successful compile leaves the key out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result.buildFailure !== undefined) object.buildFailure = result.buildFailure;
    // ```
    if let Some(detail) = result.build_failure.as_deref() {
        object.set(
            "buildFailure".to_string(),
            JsValue::string(detail),
        );
    }
    // What: Wrap the ordered members in one JSON value.
    // Why:  The results writer accepts the shared value tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return object;
    // ```
    return JsValue::object(object);
}

/// Build the JSON array of every result in table order.
///
/// What:
///     `results_json_value` maps each result through `result_json_value` into one array.
///     Its sibling an iterator serializer would add a second JSON path.
/// Why:
///     the results file is this array rendered with two-space indentation and one newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// results.map((result) => ({ ...result }));
/// ```
pub fn results_json_value(results: &[PlantedControlResult]) -> JsValue {
    // What: `items` collects one ordered JSON value per result.
    // Why:  Array order is the table order the serial runner used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items = [];
    // ```
    let mut items: Vec<JsValue> = Vec::new();
    // What: Visit each result in order and append its object.
    // Why:  The results file keeps one entry per planted control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const result of results) items.push(result);
    // ```
    for result in results.iter() {
        items.push(result_json_value(result));
    }
    // What: Wrap the owned items in one JSON array.
    // Why:  The evidence JSON writer renders top-level arrays with the same layout as objects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return items;
    // ```
    return JsValue::array(items);
}
