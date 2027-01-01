//! What:
//!  The trace reader and validator:
//!  parsed JSON becomes a checked `CommitShapeTrace` or a named rejection.
//! Why:
//!  The committed trace stays readable across the port,
//!  and malformed,
//!  out-of-range or unknown-kind documents must be refused with the captured error messages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-shape-trace-fixture.ts
//! export function assertCommitShapeTrace(value: unknown): CommitShapeTrace;
//! ```

/// What:
///  `fmt` supplies the `Display` implementation for the reader error.
/// Why:
///  Callers can print a read failure without matching its variant first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import needed: toString is built in.
/// ```
use std::fmt;

/// What:
///  `Value` is the parsed JSON tree the validator walks,
///  keeping the same order of field checks as the TypeScript reference.
/// Why:
///  Validation must accept the reference's valid documents and reject every fixture's malformed shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value: unknown = JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  The typed trace model the reader returns.
/// Why:
///  Validation produces the same structure the anonymizer and writer use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShape, CommitShapeTrace, ShapeChange } from './commit-shape-trace-fixture.ts';
/// ```
use crate::commit_shape_trace::{
    CommitShape,
    CommitShapeTrace,
    ShapeChange,
    ShapeChangeKind,
    ShapeMode,
};

/// What:
///  The trace error type for schema,
///  count and range failures.
/// Why:
///  The rejection fixtures pin its name and messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new CommitShapeTraceError('trace path ID out of range');
/// ```
use crate::commit_shape_trace_error::CommitShapeTraceError;

/// What:
///  The safe-integer limit from the JavaScript number rules.
/// Why:
///  JSON counts in the reference must be non-negative safe integers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isSafeInteger(value) && value >= 0;
/// ```
use crate::commit_shape_js_number::MAX_SAFE_INTEGER;

/// What:
///  A trace document read failure,
///  either malformed JSON text or a rejected document.
/// Why:
///  The reference separates `JSON.parse` (`SyntaxError`) from `assertCommitShapeTrace`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { const value = JSON.parse(text); assertCommitShapeTrace(value); } catch (error) {}
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TraceReadError {
    /// The input text was not valid JSON.
    Json {
        /// The JSON parser's reason.
        message: String,
    },
    /// The JSON value failed trace validation.
    Trace(
        /// The validation rejection to report.
        CommitShapeTraceError,
    ),
}

/// What:
///  Read the captured name and message of a reader error.
/// Why:
///  Fixture comparisons check the name and message separately,
///  as the captured errors were stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: error.name, message: error.message }
/// ```
impl TraceReadError {
    /// What:
    ///  The error name,
    ///  `SyntaxError` for malformed JSON text or the trace error's name.
    /// Why:
    ///  The reference throws the two error classes from its two stages.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            TraceReadError::Json {
                ..
            } => "SyntaxError",
            TraceReadError::Trace(error) => error.name(),
        };
    }

    /// What:
    ///  The error message of the failing stage.
    /// Why:
    ///  The rejection fixtures store this text without stack frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.message;
    /// ```
    pub fn message(&self) -> &str {
        return match self {
            TraceReadError::Json {
                message,
            } => message,
            TraceReadError::Trace(error) => error.message(),
        };
    }
}

/// What:
///  Print the failure message.
/// Why:
///  A display form keeps diagnostics short;
///  the name remains available through `name`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
impl fmt::Display for TraceReadError {
    /// What:
    ///  Write the message of the failing stage.
    /// Why:
    ///  Display of an error shows the reason without stack frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(this.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message());
    }
}

/// What:
///  Read a JSON value as a non-negative safe integer,
///  applying JavaScript's number rules.
/// Why:
///  The reference uses `Number.isSafeInteger` on parsed JSON numbers,
///  which accepts `1` and `1.0` but not fractions or large magnitudes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCount(value: unknown): value is number;
/// ```
fn count_from_json(value: &Value) -> Option<u64> {
    let Value::Number(number) = value else {
        return None;
    };
    if let Some(unsigned) = number.as_u64() {
        if unsigned > MAX_SAFE_INTEGER as u64 {
            return None;
        }
        return Some(unsigned);
    }
    if let Some(signed) = number.as_i64() {
        if !(0..=MAX_SAFE_INTEGER).contains(&signed) {
            return None;
        }
        return Some(signed as u64);
    }
    let float: f64 = number.as_f64()?;
    if !float.is_finite() || float.fract() != 0.0 || float < 0.0 || float > MAX_SAFE_INTEGER as f64
    {
        return None;
    }
    return Some(float as u64);
}

/// What:
///  Map the JSON spelling of a change kind to the trace enum.
/// Why:
///  Unknown kinds such as `copy` are rejected as a malformed commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHAPE_KINDS = new Set(['add', 'delete', 'modify', 'rename']);
/// ```
fn shape_change_kind_from_json(text: &str) -> Option<ShapeChangeKind> {
    return match text {
        "add" => Some(ShapeChangeKind::Add),
        "delete" => Some(ShapeChangeKind::Delete),
        "modify" => Some(ShapeChangeKind::Modify),
        "rename" => Some(ShapeChangeKind::Rename),
        _ => None,
    };
}

/// What:
///  Map the JSON spelling of an entry mode to the trace enum.
/// Why:
///  Unknown modes such as `directory` are rejected as a malformed commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHAPE_MODES = new Set(['executable', 'file', 'gitlink', 'symlink']);
/// ```
fn shape_mode_from_json(text: &str) -> Option<ShapeMode> {
    return match text {
        "executable" => Some(ShapeMode::Executable),
        "file" => Some(ShapeMode::File),
        "gitlink" => Some(ShapeMode::Gitlink),
        "symlink" => Some(ShapeMode::Symlink),
        _ => None,
    };
}

/// What:
///  Read one change object when every declared field has its required type.
/// Why:
///  The commit validator accepts a commit only when all of its changes pass this check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isShapeChange(value: unknown): value is ShapeChange;
/// ```
fn parse_shape_change(value: &Value) -> Option<ShapeChange> {
    let object = value.as_object()?;
    let kind: ShapeChangeKind = shape_change_kind_from_json(object.get("kind")?.as_str()?)?;
    let mode: ShapeMode = shape_mode_from_json(object.get("mode")?.as_str()?)?;
    let path: u64 = count_from_json(object.get("path")?)?;
    let from: Option<u64> = match object.get("from") {
        None => None,
        Some(from_value) => Some(count_from_json(from_value)?),
    };
    let size: u64 = count_from_json(object.get("size")?)?;
    let binary: bool = object.get("binary")?.as_bool()?;
    let added: u64 = count_from_json(object.get("added")?)?;
    let deleted: u64 = count_from_json(object.get("deleted")?)?;
    return Some(ShapeChange {
        kind,
        path,
        from,
        mode,
        size: i64::try_from(size).ok()?,
        binary,
        added,
        deleted,
    });
}

/// What:
///  Read one commit object when its `changes` array holds only valid changes.
/// Why:
///  A malformed commit is filtered out so the top-level count check can reject the document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCommitShape(value: unknown): value is CommitShape;
/// ```
fn parse_commit_shape(value: &Value) -> Option<CommitShape> {
    let object = value.as_object()?;
    let change_values = object.get("changes").and_then(Value::as_array)?;
    let mut changes: Vec<ShapeChange> = Vec::new();
    for change_value in change_values {
        let change: ShapeChange = parse_shape_change(change_value)?;
        changes.push(change);
    }
    return Some(CommitShape {
        changes,
    });
}

/// What:
///  Validate a parsed JSON value as a trace document.
/// Why:
///  Schema,
///  header,
///  commit counts and path IDs are checked in the reference's order with its exact messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertCommitShapeTrace(value: unknown): CommitShapeTrace;
/// ```
pub fn assert_commit_shape_trace(value: &Value) -> Result<CommitShapeTrace, CommitShapeTraceError> {
    let Some(object) = value.as_object() else {
        return Err(CommitShapeTraceError::new(
            "trace schema mismatch".to_string(),
        ));
    };
    let schema_matches: bool = match object.get("schemaVersion") {
        Some(version) => count_from_json(version) == Some(1),
        None => false,
    };
    if !schema_matches {
        return Err(CommitShapeTraceError::new(
            "trace schema mismatch".to_string(),
        ));
    }
    let Some(source) = object.get("source").and_then(Value::as_str) else {
        return Err(CommitShapeTraceError::new(
            "trace header fields malformed".to_string(),
        ));
    };
    let Some(commit_count) = object.get("commitCount").and_then(count_from_json) else {
        return Err(CommitShapeTraceError::new(
            "trace header fields malformed".to_string(),
        ));
    };
    let Some(path_count) = object.get("pathCount").and_then(count_from_json) else {
        return Err(CommitShapeTraceError::new(
            "trace header fields malformed".to_string(),
        ));
    };
    let Some(commit_values) = object.get("commits").and_then(Value::as_array) else {
        return Err(CommitShapeTraceError::new(
            "trace header fields malformed".to_string(),
        ));
    };
    let mut commits: Vec<CommitShape> = Vec::new();
    for commit_value in commit_values {
        if let Some(commit) = parse_commit_shape(commit_value) {
            commits.push(commit);
        }
    }
    if commits.len() != commit_values.len() || commits.len() as u64 != commit_count {
        return Err(CommitShapeTraceError::new(
            "trace commit count mismatch or malformed commit".to_string(),
        ));
    }
    for commit in &commits {
        for change in &commit.changes {
            if change.path >= path_count {
                return Err(CommitShapeTraceError::new(
                    "trace path ID out of range".to_string(),
                ));
            }
            if let Some(from) = change.from
                && from >= path_count
            {
                return Err(CommitShapeTraceError::new(
                    "trace path ID out of range".to_string(),
                ));
            }
        }
    }
    return Ok(CommitShapeTrace {
        schema_version: 1,
        source: source.to_string(),
        commit_count,
        path_count,
        commits,
    });
}

/// What:
///  Parse trace JSON text and validate the document.
/// Why:
///  Callers read a trace file without handling JSON parsing separately,
///  while getting the failing stage's name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertCommitShapeTrace(JSON.parse(text));
/// ```
pub fn parse_commit_shape_trace(text: &str) -> Result<CommitShapeTrace, TraceReadError> {
    let value: Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Err(TraceReadError::Json {
                message: error.to_string(),
            });
        }
    };
    return match assert_commit_shape_trace(&value) {
        Ok(trace) => Ok(trace),
        Err(error) => Err(TraceReadError::Trace(error)),
    };
}

/// What:
///  Tests for the trace reader and validator.
/// Why:
///  Every accepted round trip and rejected trace fixture is checked here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // commit_shape_trace_reader_tests.rs
/// ```
#[cfg(test)]
#[path = "commit_shape_trace_reader_tests.rs"]
mod tests;
