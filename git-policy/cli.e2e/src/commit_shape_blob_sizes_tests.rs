//! What:
//!  Tests for blob ID collection and blob-size parsing.
//! Why:
//!  The captured blob fixtures are the oracle,
//!  and gitlinks and absent sides must not ask Git for a blob.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit_shape_blob_sizes_tests.rs
//! ```

use serde_json::Value;

use crate::commit_shape_blob_sizes::{
    collect_blob_oids,
    parse_blob_sizes,
};
use crate::commit_shape_log_parser::{
    LineCount,
    ParsedChange,
    ParsedCommit,
    RawChangeStatus,
    parse_commit_shape_log,
};

/// What:
///  Read a fixture file from the package's reference fixture directory.
/// Why:
///  The captured TypeScript outputs stay the oracle without copying them into test sources.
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
///  Check `collectBlobOids` against the captured expected JSON.
/// Why:
///  Order and uniqueness are part of the batch-check input and the trace output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(collectBlobOids(parsed)).toEqual(expected);
/// ```
#[test]
fn lists_each_recorded_blob_once_in_first_appearance_order() {
    let raw: String = fixture("toy-repository.raw-log.input");
    let commits: Vec<ParsedCommit> = parse_commit_shape_log(&raw).expect("the captured log parses");
    let oids: Vec<String> = collect_blob_oids(&commits);
    let actual: Value = serde_json::to_value(&oids).expect("blob IDs serialize to JSON");
    let expected: Value = serde_json::from_str(&fixture("toy-repository.blob-oids.expected.json"))
        .expect("the expected blob IDs are JSON");
    assert_eq!(actual, expected);
}

/// What:
///  Check `parseBlobSizes` against the captured expected JSON mapping.
/// Why:
///  Byte sizes drive the trace size fields and must keep every blob ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Object.fromEntries(parseBlobSizes(text))).toEqual(expected);
/// ```
#[test]
fn parses_the_captured_batch_check_output() {
    let sizes = parse_blob_sizes(&fixture("toy-repository.blob-sizes.input"))
        .expect("the captured batch-check output parses");
    let mut actual = serde_json::Map::new();
    for (oid, size) in &sizes {
        actual.insert(oid.clone(), Value::from(*size));
    }
    let expected: Value = serde_json::from_str(&fixture("toy-repository.blob-sizes.expected.json"))
        .expect("the expected sizes are JSON");
    assert_eq!(Value::Object(actual), expected);
}

/// What:
///  Check that a missing object line reports the captured error.
/// Why:
///  `git cat-file` answers `missing` for an absent object and a trace must refuse that answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parseBlobSizes('abc missing\n')).toThrow(CommitShapeTraceError);
/// ```
#[test]
fn rejects_a_batch_check_line_without_a_numeric_size() {
    let input: String = fixture("blob-sizes-missing.input");
    let error = parse_blob_sizes(&input).expect_err("a missing object has no size");
    let expected: Value = serde_json::from_str(&fixture("blob-sizes-missing.error.json"))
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

/// What:
///  Check the branches no real toy capture exercises:
///  gitlinks,
///  absent sides,
///  duplicates and blank batch-check lines.
/// Why:
///  Gitlinks have no blob,
///  and a copy's or rename's recorded side must be sized exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oids = collectBlobOids(parseCommitShapeLog(text));
/// ```
#[test]
fn skips_gitlinks_absent_sides_and_duplicates() {
    let zero: String = "0".repeat(40);
    let oid_a: String = "a".repeat(40);
    let oid_b: String = "b".repeat(40);
    let changes: Vec<ParsedChange> = vec![
        ParsedChange {
            status: RawChangeStatus::A,
            src_mode: "000000".to_string(),
            dst_mode: "160000".to_string(),
            src_oid: zero.clone(),
            dst_oid: oid_a.clone(),
            path: "sub".to_string(),
            from_path: None,
            added: LineCount::Lines(0),
            deleted: 0,
        },
        ParsedChange {
            status: RawChangeStatus::A,
            src_mode: "000000".to_string(),
            dst_mode: "100644".to_string(),
            src_oid: zero.clone(),
            dst_oid: oid_b.clone(),
            path: "file".to_string(),
            from_path: None,
            added: LineCount::Lines(1),
            deleted: 0,
        },
        ParsedChange {
            status: RawChangeStatus::D,
            src_mode: "100644".to_string(),
            dst_mode: "000000".to_string(),
            src_oid: oid_b.clone(),
            dst_oid: zero.clone(),
            path: "file".to_string(),
            from_path: None,
            added: LineCount::Lines(0),
            deleted: 1,
        },
    ];
    let commits: Vec<ParsedCommit> = vec![ParsedCommit {
        changes,
    }];
    assert_eq!(collect_blob_oids(&commits), vec![oid_b]);
    assert!(!oid_a.is_empty());
    let sizes = parse_blob_sizes("abc 12\n\ndef 0\n").expect("blank lines are skipped");
    assert_eq!(sizes.get("abc"), Some(&12));
    assert_eq!(sizes.get("def"), Some(&0));
}
