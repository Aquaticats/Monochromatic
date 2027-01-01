//! What:
//!  Tests for the trace reader and validator.
//! Why:
//!  The accepted traces must round-trip byte for byte,
//!  including the committed tracked trace,
//!  and every captured rejection must keep its message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit_shape_trace_reader_tests.rs
//! ```

use serde_json::Value;

use crate::commit_shape_trace::serialize_commit_shape_trace;
use crate::commit_shape_trace_reader::{
    TraceReadError,
    parse_commit_shape_trace,
};

/// What:
///  Read one captured fixture file.
/// Why:
///  The fixture directory is the durable TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = await readFile(new URL(path, import.meta.url), 'utf8');
/// ```
fn fixture(name: &str) -> String {
    let path: String = format!(
        "{}/fixtures/commit-shape-trace/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    return std::fs::read_to_string(path).expect("a captured fixture file is readable");
}

/// What:
///  Read the committed trace from the wrapper package's end-to-end folder.
/// Why:
///  The tracked trace is cited rather than copied into the fixture directory,
///  and the round trip proves it stays readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = await readFile('package/git-policy/cli/e2e/commit-shape-trace.json', 'utf8');
/// ```
fn tracked_trace() -> String {
    let path: String = format!(
        "{}/../cli/e2e/commit-shape-trace.json",
        env!("CARGO_MANIFEST_DIR")
    );
    return std::fs::read_to_string(path).expect("the tracked trace is readable");
}

/// What:
///  Check each accepted trace fixture round-trips byte for byte.
/// Why:
///  The reader and writer must preserve the committed layout and field order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(serializeCommitShapeTrace(assertCommitShapeTrace(JSON.parse(text)))).toBe(text);
/// ```
#[test]
fn round_trips_each_accepted_trace_fixture_and_the_tracked_trace() {
    let accepted: [&str; 3] = [
        "toy-repository.trace.json",
        "toy-repository.trace.limit-1.json",
        "toy-repository.trace.limit-2.json",
    ];
    for name in accepted {
        let text: String = fixture(name);
        let trace = parse_commit_shape_trace(&text).expect("an accepted trace parses");
        assert_eq!(serialize_commit_shape_trace(&trace), text);
    }
    let text: String = tracked_trace();
    let trace = parse_commit_shape_trace(&text).expect("the tracked trace parses");
    let expected: Value = serde_json::from_str(&fixture("tracked-trace.round-trip.expected.json"))
        .expect("the expected summary is JSON");
    assert_eq!(expected["byteIdentical"].as_bool(), Some(true));
    assert_eq!(
        expected["schemaVersion"].as_u64(),
        Some(trace.schema_version)
    );
    assert_eq!(expected["commitCount"].as_u64(), Some(trace.commit_count));
    assert_eq!(expected["pathCount"].as_u64(), Some(trace.path_count));
    assert_eq!(expected["source"].as_str(), Some(trace.source.as_str()));
    assert_eq!(serialize_commit_shape_trace(&trace), text);
}

/// What:
///  Check every captured rejected trace document against its error fixture.
/// Why:
///  Schema,
///  header,
///  count and range failures must keep the reference names and messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => assertCommitShapeTrace(JSON.parse(text))).toThrow(CommitShapeTraceError);
/// ```
#[test]
fn rejects_each_captured_malformed_trace_with_its_message() {
    let cases: [&str; 7] = [
        "trace-schema-mismatch",
        "trace-not-object",
        "trace-header-malformed",
        "trace-count-mismatch",
        "trace-path-out-of-range",
        "trace-unknown-kind",
        "trace-unknown-mode",
    ];
    for case in cases {
        let input: String = fixture(&format!("{case}.input.json"));
        let error = parse_commit_shape_trace(&input).expect_err("the malformed trace is rejected");
        let expected: Value = serde_json::from_str(&fixture(&format!("{case}.error.json")))
            .expect("the error fixture is JSON");
        assert_eq!(
            error.name(),
            expected["name"].as_str().expect("a name string")
        );
        assert_eq!(
            error.message(),
            expected["message"].as_str().expect("a message string")
        );
    }
}

/// What:
///  Check branches beyond the captured rejections:
///  torn JSON,
///  a rename source out of range,
///  an invalid header count and a numeric-float spelling.
/// Why:
///  The reader rejects every malformed field and accepts a safely integral JSON float like JavaScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parseCommitShapeTrace('{')).toThrow(SyntaxError);
/// ```
#[test]
fn distinguishes_json_syntax_errors_and_checks_rename_sources() {
    let torn = parse_commit_shape_trace("{").expect_err("torn JSON is rejected");
    assert_eq!(torn.name(), "SyntaxError");
    assert!(matches!(torn, TraceReadError::Json { .. }));
    let negative_header: String =
        ["{\"schemaVersion\":1,\"source\":\"\",\"commitCount\":0,\"pathCount\":-1,\"commits\":[]}"]
            .join("");
    let header_error =
        parse_commit_shape_trace(&negative_header).expect_err("a negative count is rejected");
    assert_eq!(header_error.message(), "trace header fields malformed");
    let rename_out_of_range: String = [
        "{\"schemaVersion\":1,\"source\":\"\",\"commitCount\":1,\"pathCount\":1,",
        "\"commits\":[{\"changes\":[{\"kind\":\"rename\",\"path\":0,\"from\":1,",
        "\"mode\":\"file\",\"size\":1,\"binary\":false,\"added\":1,\"deleted\":0}]}]}",
    ]
    .join("");
    let range_error = parse_commit_shape_trace(&rename_out_of_range)
        .expect_err("an out-of-range rename source is rejected");
    assert_eq!(range_error.message(), "trace path ID out of range");
    let float_spelling: String = [
        "{\"schemaVersion\":1.0,\"source\":\"\",\"commitCount\":1.0,\"pathCount\":1.0,",
        "\"commits\":[{\"changes\":[{\"kind\":\"add\",\"path\":0.0,\"mode\":\"file\",",
        "\"size\":1.0,\"binary\":false,\"added\":1.0,\"deleted\":0.0,\"extra\":true}]}]}",
    ]
    .join("");
    let trace =
        parse_commit_shape_trace(&float_spelling).expect("integral floats are safe integers");
    assert_eq!(trace.commit_count, 1);
    let serialized: String = serialize_commit_shape_trace(&trace);
    assert!(!serialized.contains("extra"));
    assert_eq!(trace.commits.len(), 1);
}
