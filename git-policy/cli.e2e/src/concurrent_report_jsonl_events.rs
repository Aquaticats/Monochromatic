//! What:
//!  Extraction of JSONL policy events from wrapper stderr and the exit consistency contract.
//! Why:
//!  Wrapper stderr interleaves real Git output with event lines,
//!  and the captured cases pin which lines decode and which contract breaches report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { checkExitConsistency, extractPolicyEvents } from './jsonl-event-fixture.ts';
//! ```

/// Import the explicit policy event and extraction models.
/// What:
///     `EventExtraction`,
/// `PolicyEvent` and `optional_string_field` carry decoded events and their captured field names.
/// Why:
///     The extractor returns the shared typed event model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { EventExtraction, PolicyEvent } from './jsonl-event-fixture.ts';
/// ```
use crate::concurrent_report_model::{
    EventExtraction,
    PolicyEvent,
    optional_string_field,
};

/// Import JavaScript number spelling for sequence issue text.
/// What:
///     `javascript_number_to_string` prints a sequence number as `String(sequence)` does in TypeScript.
/// Why:
///     Sequence mismatch issues include the exact observed sequence spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(event.sequence)
/// ```
use crate::seeded_random_number_text::javascript_number_to_string;

/// Import serialization traits for the exit-consistency input record.
/// What:
///     `Deserialize` and `Serialize` map the check fields to captured JSON names.
/// Why:
///     Fixture inputs are parsed through the same field names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the JSON value model used to check untrusted candidate lines.
/// What:
///     `Value` represents any parsed JSON value.
/// Why:
///     Candidate lines are parsed into general JSON before fields are checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed: unknown = JSON.parse(line);
/// ```
use serde_json::Value;

/// What:
///  Input to the exit-consistency contract checker.
/// Why:
///  The checker reads the process exit code together with decoded events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckInput = { exitCode: number; events: readonly PolicyEvent[] };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExitConsistencyCheck {
    /// Process exit code.
    pub exit_code: f64,
    /// Decoded events in emission order.
    pub events: Vec<PolicyEvent>,
}

/// What:
///  One candidate line's decoding result.
/// Why:
///  Ignored trust warnings must disappear while issues and events keep their own orders in the final extraction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// PolicyEvent | string | ''
/// ```
#[derive(Debug)]
enum DecodedLine {
    /// A decoded policy event.
    Event {
        /// The decoded event.
        event: PolicyEvent,
    },
    /// A trust warning ignored by the event contract.
    Ignored,
    /// A decoding problem line.
    Issue {
        /// Human-readable decoding problem.
        issue: String,
    },
}

/// What:
///  Decode one candidate line that opens with `{`.
/// Why:
///  It applies object,
///  schema,
///  trust-warning and field checks in the captured TypeScript order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decodeEventLine(line): PolicyEvent | string | ''
/// ```
fn decode_event_line(line: &str) -> DecodedLine {
    let parsed: Value = match serde_json::from_str::<Value>(line) {
        Ok(value) => value,
        Err(error) => {
            return DecodedLine::Issue {
                issue: format!("malformed JSONL line ({error}): {line}"),
            };
        }
    };
    let Value::Object(fields) = parsed else {
        return DecodedLine::Issue {
            issue: format!("JSONL line is not an object: {line}"),
        };
    };
    let schema_ok: bool = fields.get("schemaVersion").and_then(Value::as_f64) == Some(1.0);
    if !schema_ok {
        return DecodedLine::Issue {
            issue: format!("JSONL line has no schemaVersion 1: {line}"),
        };
    }
    let event_type_field: Option<&str> = fields.get("type").and_then(Value::as_str);
    if event_type_field == Some("trust-warning") {
        return DecodedLine::Ignored;
    }
    let sequence_field: Option<f64> = fields.get("sequence").and_then(Value::as_f64);
    let Some(sequence) = sequence_field else {
        return DecodedLine::Issue {
            issue: format!("JSONL event lacks sequence or type: {line}"),
        };
    };
    let Some(event_type) = event_type_field else {
        return DecodedLine::Issue {
            issue: format!("JSONL event lacks sequence or type: {line}"),
        };
    };
    let event: PolicyEvent = PolicyEvent {
        sequence,
        event_type: String::from(event_type),
        severity: optional_string_field(&fields, "severity"),
        code: optional_string_field(&fields, "code"),
        oid: optional_string_field(&fields, "oid"),
    };
    return DecodedLine::Event {
        event,
    };
}

/// What:
///  Extract policy events and decoding issues from wrapper stderr.
/// Why:
///  Only lines opening with `{` are candidates,
///  trust warnings are ignored,
///  and sequence gaps report after line issues.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// extractPolicyEvents(stderr): EventExtraction
/// ```
pub fn extract_policy_events(stderr: &str) -> EventExtraction {
    // What: Collect decoded events and line issues in input order.
    // Why:  Events and issues are separated into their final lists later.
    let mut events: Vec<PolicyEvent> = Vec::new();
    let mut issues: Vec<String> = Vec::new();
    for line in stderr.split('\n') {
        if !line.starts_with('{') {
            continue;
        }
        match decode_event_line(line) {
            DecodedLine::Event {
                event,
            } => events.push(event),
            DecodedLine::Ignored => {}
            DecodedLine::Issue {
                issue,
            } => issues.push(issue),
        }
    }
    // What: Check each event's sequence against its event index.
    // Why:  Mismatches are appended after all line decoding issues.
    for (index, event) in events.iter().enumerate() {
        let expected: f64 = index as f64;
        if event.sequence != expected {
            issues.push(format!(
                "event {index} has sequence {}",
                javascript_number_to_string(event.sequence)
            ));
        }
    }
    return EventExtraction {
        events,
        issues,
    };
}

/// What:
///  Report every breach of the stream and exit contract.
/// Why:
///  The observation gatherer records each breach beside the attempt or command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkExitConsistency({ exitCode, events }): readonly string[]
/// ```
pub fn check_exit_consistency(check: &ExitConsistencyCheck) -> Vec<String> {
    // What: Find engine failures, the first landed event and blocking findings.
    // Why:  Every contract rule is expressed from these three facts.
    let mut engine_failure: bool = false;
    let mut landed_index: Option<usize> = None;
    let mut blocking: bool = false;
    for (index, event) in check.events.iter().enumerate() {
        if event.event_type.as_str() == "engine-failure" {
            engine_failure = true;
        }
        if event.event_type.as_str() == "commit-landed" && landed_index.is_none() {
            landed_index = Some(index);
        }
        if event.event_type.as_str() == "core-finding" {
            blocking = true;
        }
        if event.event_type.as_str() == "finding" && event.severity.as_deref() == Some("error") {
            blocking = true;
        }
    }
    // What: Evaluate the five contract rules in the TypeScript order.
    // Why:  Captured violation lists depend on that exact order and wording.
    let mut violations: Vec<String> = Vec::new();
    if engine_failure && check.exit_code != 2.0 {
        violations.push(format!(
            "engine-failure event with exit {}",
            javascript_number_to_string(check.exit_code)
        ));
    }
    if landed_index.is_some() && check.exit_code != 2.0 {
        violations.push(format!(
            "commit-landed event with exit {}",
            javascript_number_to_string(check.exit_code)
        ));
    }
    if let Some(index) = landed_index
        && index != check.events.len() - 1
    {
        violations.push(String::from("commit-landed is not the final event"));
    }
    if blocking && !engine_failure && landed_index.is_none() && check.exit_code != 1.0 {
        violations.push(format!(
            "blocking finding with exit {}",
            javascript_number_to_string(check.exit_code)
        ));
    }
    if check.exit_code == 0.0 && (blocking || engine_failure || landed_index.is_some()) {
        violations.push(String::from("exit 0 with a blocking event"));
    }
    return violations;
}

/// What:
///  Unit controls for JSONL event extraction and exit consistency.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_report_jsonl_events_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_report_jsonl_events_tests.rs"]
mod tests;
