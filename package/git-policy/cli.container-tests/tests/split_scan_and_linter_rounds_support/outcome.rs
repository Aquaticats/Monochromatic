//! What:
//!  Outcome normalization for the split scan and linter reference corpus.
//! Why:
//!  The captured oracle replaces the disposable root with `<root>` and
//!  operating system error detail with `<os-error>`,
//!  while keeping the error name,
//!  code and path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! normalizeOutcome(actual, root)
//! ```

/// Import the round error whose fields are normalized.
use git_policy_cli_container_tests::split_scan_and_linter_rounds::SplitScanAndLinterRoundsError;
/// Import JSON map and value types for building envelopes without `json!`.
use serde_json::{
    Map,
    Value,
};

/// What:
///  Replace every occurrence of the disposable root in one text.
/// Why:
///  Paths and messages captured from TypeScript name the temporary root,
///  while the committed oracle uses `<root>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>');
/// ```
pub fn replace_root(
    text: &str,
    root: &str,
) -> String {
    if root.is_empty() {
        return text.to_owned();
    }
    return text.replace(root, "<root>");
}

/// What:
///  Replace the captured `<root>` placeholder with the disposable root.
/// Why:
///  A captured linter response or argument array uses the placeholder,
///  and the Rust reading receives the materialized tree's own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('<root>').join(root);
/// ```
pub fn with_root(
    text: &str,
    root: &str,
) -> String {
    if root.is_empty() {
        return text.to_owned();
    }
    return text.replace("<root>", root);
}

/// What:
///  Replace the root inside every string of a JSON value.
/// Why:
///  Paths and messages reach the compared outcome inside strings and arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeRootValue(value: unknown, root: string): unknown
/// ```
pub fn normalize_root_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(replace_root(text.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_root_value(item, root))
                .collect(),
        ),
        Value::Object(members) => {
            // The normalized members in the same order.
            let mut out: Map<String, Value> = Map::new();
            for (key, inner) in members {
                let _ = out.insert(key.clone(), normalize_root_value(inner, root));
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

// Whether a sentence carries an operating-system read error detail.
fn has_os_error(text: &str) -> bool {
    return text.contains("(os error ")
        || text.contains("EACCES:")
        || text.contains("ENOENT:")
        || text.contains("EISDIR:")
        || text.contains("Permission denied");
}

/// What:
///  The normalized refusal record for a typed round error.
/// Why:
///  The oracle compares the class name,
///  message and any code or path,
///  with the operating system's wording replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ name, message: hasOsError(message) ? '<os-error>' : message, code?, path? })
/// ```
pub fn error_record(
    error: &SplitScanAndLinterRoundsError,
    root: &str,
) -> Value {
    // The normalized refusal members.
    let mut record: Map<String, Value> = Map::new();
    let _ = record.insert(
        "name".to_owned(),
        Value::String(error.name().to_owned()),
    );
    // What: `replaced` is the refusal sentence with the disposable root named.
    // Why:  Operating-system wording varies,
    //  so a sentence carrying it becomes the shared placeholder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const replaced = normalizeRoot(error.message, root);
    // const message = hasOsError(replaced) ? '<os-error>' : replaced;
    // ```
    let replaced: String = replace_root(error.message().as_str(), root);
    let message: String = if has_os_error(replaced.as_str()) {
        "<os-error>".to_owned()
    } else {
        replaced
    };
    let _ = record.insert("message".to_owned(), Value::String(message));
    if let Some(code) = error.code() {
        let _ = record.insert("code".to_owned(), Value::String(code.to_owned()));
    }
    if let Some(path) = error.path() {
        let _ = record.insert(
            "path".to_owned(),
            Value::String(replace_root(path.to_string_lossy().as_ref(), root)),
        );
    }
    return Value::Object(record);
}

/// What:
///  One captured success outcome.
/// Why:
///  Every case wraps its value with `ok` and `value`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, value: normalizeRootValue(value, root) }
/// ```
pub fn success_outcome(
    value: Value,
    root: &str,
) -> Value {
    let mut envelope: Map<String, Value> = Map::new();
    let _ = envelope.insert("ok".to_owned(), Value::Bool(true));
    let _ = envelope.insert(
        "value".to_owned(),
        normalize_root_value(&value, root),
    );
    return Value::Object(envelope);
}

/// What:
///  One captured refusal outcome.
/// Why:
///  Rejection cases compare the normalized error record beside `ok: false`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: normalizeError(error, root) }
/// ```
pub fn failure_outcome(
    error: &SplitScanAndLinterRoundsError,
    root: &str,
) -> Value {
    let mut envelope: Map<String, Value> = Map::new();
    let _ = envelope.insert("ok".to_owned(), Value::Bool(false));
    let _ = envelope.insert("error".to_owned(), error_record(error, root));
    return Value::Object(envelope);
}

/// What:
///  Assert one normalized outcome equals its captured expectation.
/// Why:
///  Every captured case compares the full JSON value,
///  including rejection fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected);
/// ```
pub fn compare_outcome(
    actual: &Value,
    expected: &Value,
    label: &str,
) {
    assert_eq!(
        actual, expected,
        "case {label} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
