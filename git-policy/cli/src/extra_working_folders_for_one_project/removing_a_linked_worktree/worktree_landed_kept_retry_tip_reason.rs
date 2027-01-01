//! What:
//!  The optional tip-kept reason field of a kept-worktree retry record.
//! Why:
//!  The retry record's code stays under the line budget and an older record without the field still reads.

use serde_json::{
    Map,
    Value,
};

/// Write the reason when the worktree was kept by its tip's unproven maker.
pub(super) fn write_reason(
    fields: &mut Map<String, Value>,
    reason: Option<&String>,
) {
    if let Some(text) = reason {
        fields.insert(String::from("tipKeptReason"), Value::from(text.as_str()));
    }
}

/// Read the reason from a record that carries it.
pub(super) fn read_reason(value: &Value) -> Result<Option<String>, String> {
    return match value.get("tipKeptReason") {
        Some(Value::String(reason)) => Ok(Some(reason.clone())),
        Some(_) => Err(String::from(
            "the kept-worktree retry record's tipKeptReason is not text",
        )),
        None => Ok(None),
    };
}

/// What:
///  One required text field of the decoded record.
/// Why:
///  A record missing a required field names no worktree a sweep could revalidate,
///  and the reader says which field is missing.
pub(super) fn text_field(
    value: &Value,
    name: &str,
) -> Result<String, String> {
    return match value.get(name).and_then(Value::as_str) {
        Some(text) => Ok(String::from(text)),
        None => Err(format!(
            "the kept-worktree retry record has no text field {name}"
        )),
    };
}
