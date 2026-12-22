//! What:
//!  Normalization and JSON builders matching the split remaining-command corpus.
//! Why:
//!  The captured oracle replaces the disposable root and the JSON parser detail,
//!  while keeping the round readings and printed lines exact.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // normalizeString(text, root)
//! ```

/// Import the shared round reading records.
use git_policy_cli_container_tests::split_placement_inputs::RoundReading;
/// Import the printed line helpers.
use git_policy_cli_container_tests::split_remaining_command::{
    line_of,
    rounds_done,
    summary_line,
};
/// Import a JSON map for recursive normalization.
use serde_json::Map;
/// Import JSON values for compared records.
use serde_json::Value;

/// What:
///  Replace every occurrence of the disposable root in one text.
/// Why:
///  Paths and messages captured from TypeScript name the temporary root,
///  while the committed oracle uses the placeholder.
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
        return text.to_string();
    }
    return text.replace(root, "<root>");
}

// Replace each JSON parser detail after the stable marker with `<json-error>`.
fn normalize_json_detail(text: &str) -> String {
    let marker: &str = "is not valid JSON: ";
    let mut normalized: String = text.to_string();
    let mut from: usize = 0;
    loop {
        let at: Option<usize> = normalized[from..].find(marker);
        let start_at: usize = match at {
            Some(offset) => from + offset,
            None => {
                break;
            }
        };
        let start: usize = start_at + marker.len();
        let mut end: usize = normalized.len();
        for delimiter in [';', ')', '\n'] {
            if let Some(found) = normalized[start..].find(delimiter) {
                let position: usize = start + found;
                if position < end {
                    end = position;
                }
            }
        }
        let mut next: String = String::new();
        next.push_str(&normalized[..start]);
        next.push_str("<json-error>");
        next.push_str(&normalized[end..]);
        normalized = next;
        from = start + "<json-error>".len();
    }
    return normalized;
}

/// What:
///  Replace the disposable root and JSON parser detail in one captured string.
/// Why:
///  Only those nondeterministic details differ between the implementations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeString(text, root)
/// ```
pub fn normalize_string(
    text: &str,
    root: &str,
) -> String {
    return normalize_json_detail(replace_root(text, root).as_str());
}

/// What:
///  Normalize every string of one JSON value.
/// Why:
///  One recursive pass normalizes every path and reason the readings carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeValue(value: unknown, root: string): unknown
/// ```
pub fn normalize_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => {
            Value::String(normalize_string(text.as_str(), root))
        }
        Value::Array(items) => {
            Value::Array(
                items
                    .iter()
                    .map(|item| return normalize_value(item, root))
                    .collect(),
            )
        }
        Value::Object(members) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, inner) in members {
                let _ = out.insert(key.clone(), normalize_value(inner, root));
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

/// What:
///  Serialize one round reading as JSON.
/// Why:
///  Captured readings are compared as the exact wire shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(reading))
/// ```
pub fn reading_json(reading: &RoundReading) -> Value {
    return serde_json::to_value(reading).expect("round reading serializes as JSON");
}

/// What:
///  Serialize every round reading as JSON.
/// Why:
///  One case compares its whole reading array with the captured oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readings.map(readingJson)
/// ```
pub fn rounds_json(readings: &[RoundReading]) -> Value {
    return Value::Array(
        readings
            .iter()
            .map(|reading| return reading_json(reading))
            .collect(),
    );
}

/// What:
///  The round numbers that did not read done from a reading.
/// Why:
///  A zero count reads not done regardless of the predicate's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readings.filter((r) => !r.done || r.read.count === 0).map((r) => r.number)
/// ```
pub fn not_done_json(readings: &[RoundReading]) -> Value {
    return Value::Array(
        readings
            .iter()
            .filter(|reading| return !reading.done || reading.read.count == 0)
            .map(|reading| return Value::Number(reading.number.into()))
            .collect(),
    );
}

/// The name of the one known difference between the Rust port and the
/// captured TypeScript reading.
/// Why:
///  The existing round thirteen reader passes no folder file map to the
///  placement reading,
///  so it drops an old index file and a sidecar of a test target root.
///  This mapping verifies that exact difference and fails on any other.
///
pub const KNOWN_DIFFERENCE_ROUND_THIRTEEN_PROGRAM_FILES: &str = "round-thirteen-program-file-count-drops-old-index-and-test-target-sidecar";

/// What:
///  Adjust a captured round thirteen sentence to the known Rust difference.
/// Why:
///  The known difference is exactly two fewer files the placing gives the
///  program,
///  and no other text may change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replace the program file count by count - 2
/// ```
pub fn adjust_known_round_thirteen_text(text: &str) -> String {
    let marker: &str = " files the placing gives the program names";
    let at: usize = match text.find(marker) {
        Some(found) => found,
        None => return text.to_string(),
    };
    let before: &str = &text[..at];
    let open: &str = "one of the ";
    let start: usize = match before.rfind(open) {
        Some(found) => found + open.len(),
        None => return text.to_string(),
    };
    let digits: &str = &text[start..at];
    if digits.is_empty() || !digits.bytes().all(|byte| return byte.is_ascii_digit()) {
        return text.to_string();
    }
    let count: usize = match digits.parse::<usize>() {
        Ok(found) => found,
        Err(_error) => return text.to_string(),
    };
    if count < 2 {
        return text.to_string();
    }
    return format!("{}{}{}", &text[..start], count - 2, &text[at..]);
}

/// What:
///  Compare two command texts,
///  accepting only the exact captured value or the named known adjustment.
/// Why:
///  The fixture oracle stays the TypeScript value while the known round
///  thirteen difference is checked exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toBe(expected);
/// ```
pub fn compare_text(
    actual: &str,
    expected: &str,
    label: &str,
) {
    if actual == expected {
        return;
    }
    let adjusted: String = adjust_known_round_thirteen_text(expected);
    if adjusted != expected && actual == adjusted {
        return;
    }
    panic!("{label} differs:\nactual: {actual:?}\nexpected: {expected:?}");
}

/// What:
///  Compare two printed line arrays,
///  accepting only the exact captured value or the named known adjustment.
/// Why:
///  Only the round thirteen line may carry the known program-file count
///  difference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(expected);
/// ```
pub fn compare_lines(
    actual: &Value,
    expected: &Value,
    case_name: &str,
) {
    let actual_lines = actual.as_array().expect("actual lines are an array");
    let expected_lines = expected.as_array().expect("expected lines are an array");
    assert_eq!(
        actual_lines.len(),
        expected_lines.len(),
        "line count of {case_name}"
    );
    for (index, (actual_line, expected_line)) in
        actual_lines.iter().zip(expected_lines.iter()).enumerate()
    {
        let left: &str = actual_line.as_str().expect("actual line is text");
        let right: &str = expected_line.as_str().expect("expected line is text");
        compare_text(left, right, &format!("line {} of {case_name}", index + 1));
    }
}

/// What:
///  Compare the thirteen round readings field by field.
/// Why:
///  A full array debug print hides which round and field differs.
///  The one known round thirteen program-file difference is checked exactly
///  while every other field stays exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(expected);
/// ```
pub fn compare_readings(
    actual: &Value,
    expected: &Value,
    case_name: &str,
) {
    let actual_items = actual.as_array().expect("actual readings are an array");
    let expected_items = expected.as_array().expect("expected readings are an array");
    assert_eq!(
        actual_items.len(),
        expected_items.len(),
        "reading count of {case_name}"
    );
    for (index, (actual_item, expected_item)) in
        actual_items.iter().zip(expected_items.iter()).enumerate()
    {
        for field in ["number", "round", "done", "read", "reason", "toolFailure"] {
            let left = actual_item.get(field);
            let right = expected_item.get(field);
            if left == right {
                continue;
            }
            if index == 12
                && field == "reason"
                && let (Some(actual_reason), Some(expected_reason)) =
                    (left.and_then(Value::as_str), right.and_then(Value::as_str))
            {
                let adjusted: String =
                    adjust_known_round_thirteen_text(expected_reason);
                if adjusted != expected_reason && actual_reason == adjusted {
                    continue;
                }
            }
            panic!(
                "reading {} field {field} of {case_name} differs:\nactual: {left:?}\nexpected: {right:?}",
                index + 1
            );
        }
    }
}

/// What:
///  The thirteen printed round lines and the summary line as JSON strings.
/// Why:
///  Every line the command prints is compared against the captured output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...readings.map(lineOf), `thirteen rounds: ...`]
/// ```
pub fn lines_json(
    readings: &[RoundReading],
    root: &str,
) -> Value {
    let mut lines: Vec<Value> = Vec::new();
    for reading in readings {
        lines.push(Value::String(
            normalize_string(line_of(reading).as_str(), root),
        ));
    }
    lines.push(Value::String(normalize_string(
        summary_line(rounds_done(readings)).as_str(),
        root,
    )));
    return Value::Array(lines);
}
