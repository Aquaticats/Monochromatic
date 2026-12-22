//! What:
//!  Reader for the JSON lines log of pruned kept references.
//! Why:
//!  The phase-kill judgement matches pruning records by reference and commit,
//!  and malformed log lines must be refused with the TypeScript messages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parsePrunedKeptReferences from './scenario-kept-reference-fixture.ts'
//! ```

/// Import the pruned record type this parser returns.
/// What:
///     `PrunedKeptReference` holds one reference,
///     commit and reason word.
/// Why:
///     The parser builds these records from each accepted JSON line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PrunedKeptReference } from './scenario-kept-reference-fixture.ts';
/// ```
use crate::scenario_kept_evidence_types::PrunedKeptReference;

/// Import the JSON value type used to read each line's fields.
/// What:
///     `Value` is serde's untyped JSON tree and is a sibling of typed structs.
/// Why:
///     The parser must distinguish a non-object,
///     an array and missing or non-string properties exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed: unknown = JSON.parse(line);
/// ```
use serde_json::Value;

/// What:
///  The error for a line whose JSON is not an object with string fields.
/// Why:
///  Structural rejections keep the exact TypeScript wording and offending line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`the pruned kept reference line is not an object: ${line}`);
/// ```
fn not_an_object_error(line: &str) -> String {
    // What: Format the TypeScript message with the original line.
    // Why: Callers and fixtures compare this rejection text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the pruned kept reference line is not an object: ${line}`;
    // ```
    return format!("the pruned kept reference line is not an object: {line}");
}

/// What:
///  The error for a line lacking a string reference,
///  commit or reason.
/// Why:
///  Missing and wrong-typed fields share one TypeScript message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`the pruned kept reference line lacks reference, commit or why: ${line}`);
/// ```
fn lacks_fields_error(line: &str) -> String {
    // What: Format the TypeScript message with the original line.
    // Why: Missing and wrong-typed fields are one rejection branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the pruned kept reference line lacks reference, commit or why: ${line}`;
    // ```
    return format!(
        "the pruned kept reference line lacks reference, commit or why: {line}"
    );
}

/// What:
///  Read the pruned kept reference log's JSON lines.
/// Why:
///  The scenario reads every pruning record in log order and refuses malformed ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePrunedKeptReferences(text: string): readonly PrunedKeptReference[] {
///   const records = [];
///   for (const line of text.split('\n')) {
///     if (line === '') continue;
///     const parsed = JSON.parse(line);
///     if (typeof parsed !== 'object' || parsed === null)
///       throw new Error(`the pruned kept reference line is not an object: ${line}`);
///     if (!('reference' in parsed) || !('commit' in parsed) || !('why' in parsed))
///       throw new Error(`the pruned kept reference line lacks reference, commit or why: ${line}`);
///     const { reference, commit, why } = parsed;
///     if (typeof reference !== 'string' || typeof commit !== 'string' || typeof why !== 'string')
///       throw new Error(`the pruned kept reference line lacks reference, commit or why: ${line}`);
///     records.push({ reference, commit, why });
///   }
///   return records;
/// }
/// ```
pub fn parse_pruned_kept_references(
    text: &str,
) -> Result<Vec<PrunedKeptReference>, String> {
    // What: Start an empty list of accepted records.
    // Why: Accepted lines are returned in the order the log records them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records: PrunedKeptReference[] = [];
    // ```
    let mut records: Vec<PrunedKeptReference> = Vec::new();
    // What: Visit each line of the log text.
    // Why: Empty lines are skipped while every other line must parse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) { ... }
    // ```
    for line in text.split('\n') {
        // What: Ignore an empty line.
        // Why: A trailing newline produces one empty line and blank lines carry no record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line === '') continue;
        // ```
        if line.is_empty() {
            continue;
        }
        // What: Parse the line as one JSON value.
        // Why: The parser judges object shape and field types after parsing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed: unknown = JSON.parse(line);
        // ```
        let parsed: Value = match serde_json::from_str::<Value>(line) {
            Ok(value) => value,
            Err(error) => return Err(format!("invalid JSON: {error}")),
        };
        // What: Read the object's fields or reject non-objects and arrays.
        // Why: TypeScript treats arrays as objects that lack the three fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof parsed !== 'object' || parsed === null) throw new Error(...);
        // ```
        let object: &serde_json::Map<String, Value> = match &parsed {
            Value::Object(map) => map,
            Value::Array(_items) => return Err(lacks_fields_error(line)),
            Value::Null
            | Value::Bool(_)
            | Value::Number(_)
            | Value::String(_) => return Err(not_an_object_error(line)),
        };
        // What: Read the three required string properties.
        // Why: Missing or non-string fields share the same rejection message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reference = parsed.reference; const commit = parsed.commit; const why = parsed.why;
        // ```
        let reference: &str = match object.get("reference").and_then(Value::as_str) {
            Some(value) => value,
            None => return Err(lacks_fields_error(line)),
        };
        // What: Read the commit string or reject the line.
        // Why: The judge matches pruning records by commit object name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const commit = parsed.commit;
        // ```
        let commit: &str = match object.get("commit").and_then(Value::as_str) {
            Some(value) => value,
            None => return Err(lacks_fields_error(line)),
        };
        // What: Read the reason word or reject the line.
        // Why: The judge accepts only the reached-a-branch reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const why = parsed.why;
        // ```
        let why: &str = match object.get("why").and_then(Value::as_str) {
            Some(value) => value,
            None => return Err(lacks_fields_error(line)),
        };
        // What: Copy the three fields into one accepted record.
        // Why: The returned record owns its strings and keeps TypeScript field order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // records.push({ reference, commit, why });
        // ```
        records.push(PrunedKeptReference {
            reference: reference.to_owned(),
            commit: commit.to_owned(),
            why: why.to_owned(),
        });
    }
    // What: Return every accepted record in log order.
    // Why: Callers compare and report prunings in the order they were logged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return records;
    // ```
    return Ok(records);
}
