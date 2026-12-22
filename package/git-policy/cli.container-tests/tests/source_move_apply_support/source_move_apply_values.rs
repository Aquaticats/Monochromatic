//! What:
//!  Shared outcome normalization and JSON comparison helpers for the fixture replay.
//! Why:
//!  Every operation records the same `{ ok, value/error, calls }` shape,
//!  normalizes the disposable root to `<root>` and operating-system wording to `<os error>`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // object_of, error_outcome, normalize_root, compare
//! ```

/// Import the move plan record and its moved path list.
use git_policy_cli_container_tests::source_move_apply_plan_types::{
    ApplyMovedPath,
    ApplyPlan,
};
/// Import the shared failure type.
use git_policy_cli_container_tests::source_move_apply_error::SourceMoveApplyError;
/// Import the undo answer record.
use git_policy_cli_container_tests::source_move_apply_undo_log::UndoAnswer;
/// Import JSON values.
use serde_json::Value;
/// Import borrowed path types.
use std::path::{
    Path,
    PathBuf,
};

use super::source_move_apply_recorded_calls::RecordedCall;
use super::source_move_apply_tree::{
    object_of,
    string_array,
};

/// The root holding the committed source-move-apply fixtures.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-apply");
}

/// Replace the disposable root text in one message with `<root>`.
pub fn normalize_text(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<root>");
}

/// Serialize one failure as the captured `{ name, message }` object.
pub fn error_value(
    error: &SourceMoveApplyError,
    root: &Path,
) -> Value {
    let message: String = if error.is_io() {
        String::from("<os error>")
    } else {
        normalize_text(error.message(), root)
    };
    return object_of(vec![
        ("name", Value::String(error.name().to_string())),
        ("message", Value::String(message)),
    ]);
}

/// Serialize recorded program calls as the fixture stores them.
pub fn calls_value(
    calls: &[RecordedCall],
    root: &Path,
) -> Value {
    let mut values: Vec<Value> = Vec::new();
    for call in calls {
        let mut words: Vec<String> = Vec::new();
        for word in &call.args {
            words.push(normalize_text(word.as_str(), root));
        }
        let cwd: String = normalize_text(call.cwd.to_string_lossy().as_ref(), root);
        values.push(object_of(vec![
            ("args", string_array(words.as_slice())),
            ("cwd", Value::String(cwd)),
        ]));
    }
    return Value::Array(values);
}

/// Build the unified outcome object for one operation.
pub fn outcome_value(
    result: Result<Option<Value>, SourceMoveApplyError>,
    calls: Vec<RecordedCall>,
    root: &Path,
) -> Value {
    let call_value: Value = calls_value(calls.as_slice(), root);
    return match result {
        Ok(Some(value)) => object_of(vec![
            ("ok", Value::Bool(true)),
            ("value", value),
            ("calls", call_value),
        ]),
        Ok(None) => object_of(vec![
            ("ok", Value::Bool(true)),
            ("calls", call_value),
        ]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            ("error", error_value(&error, root)),
            ("calls", call_value),
        ]),
    };
}

/// Build the nested outcome object a stop result uses.
pub fn undo_outcome_value(
    result: Result<UndoAnswer, SourceMoveApplyError>,
    root: &Path,
) -> Value {
    return match result {
        Ok(answer) => object_of(vec![
            ("ok", Value::Bool(true)),
            (
                "value",
                serde_json::to_value(&answer).expect("undo answer serializes"),
            ),
        ]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            ("error", error_value(&error, root)),
        ]),
    };
}

/// Parse one plan from the captured input value.
pub fn plan_of(input: &Value) -> ApplyPlan {
    return serde_json::from_value(input["plan"].clone()).expect("captured plan is valid");
}

/// Parse one moved path list from a captured value.
pub fn moved_of(value: &Value) -> Vec<ApplyMovedPath> {
    return serde_json::from_value(value.clone()).expect("captured moved list is valid");
}

/// Parse one JSON array of strings directly.
pub fn string_list(value: &Value) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    if let Some(entries) = value.as_array() {
        for entry in entries {
            strings.push(entry.as_str().expect("entry is a string").to_string());
        }
    }
    return strings;
}

/// Compare one actual outcome with the fixture's expected object.
pub fn compare(
    case_name: &str,
    actual: &Value,
    expected: &Value,
) {
    assert_eq!(
        actual, expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
