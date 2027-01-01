//! What:
//!  Tests for anonymization and trace serialization.
//! Why:
//!  The captured toy trace is the byte-for-byte oracle,
//!  and the synthetic cases cover missing sizes,
//!  gitlinks,
//!  unsupported modes and an empty commit list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit_shape_trace_tests.rs
//! ```

use std::collections::HashMap;

use crate::commit_shape_blob_sizes::{
    BlobSizes,
    parse_blob_sizes,
};
use crate::commit_shape_log_parser::{
    LineCount,
    ParsedChange,
    ParsedCommit,
    RawChangeStatus,
    parse_commit_shape_log,
};
use crate::commit_shape_trace::{
    CommitShapeTrace,
    ShapeChangeKind,
    ShapeMode,
    anonymize_commit_shapes,
    serialize_commit_shape_trace,
    shape_mode,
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
///  Build the provenance text the generator writes for a commit count.
/// Why:
///  The source field is derived from the count of parsed commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `newest ${commits.length} non-merge commits of the Monochromatic repository, oldest first`
/// ```
fn source_text(commit_count: usize) -> String {
    return format!(
        "newest {commit_count} non-merge commits of the Monochromatic repository, oldest first"
    );
}

/// What:
///  Anonymize the parsed toy log and compare its serialized trace bytes.
/// Why:
///  Path IDs,
///  sizes,
///  binary flags and one-commit-per-line formatting must match the capture exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(serializeCommitShapeTrace(trace)).toBe(expectedText);
/// ```
#[test]
fn writes_the_captured_toy_trace_byte_for_byte() {
    let commits: Vec<ParsedCommit> =
        parse_commit_shape_log(&fixture("toy-repository.raw-log.input"))
            .expect("the toy log parses");
    let sizes: BlobSizes = parse_blob_sizes(&fixture("toy-repository.blob-sizes.input"))
        .expect("the toy blob sizes parse");
    let source: String = source_text(commits.len());
    let trace: CommitShapeTrace =
        anonymize_commit_shapes(&commits, &sizes, &source).expect("every toy blob has a size");
    assert_eq!(
        serialize_commit_shape_trace(&trace),
        fixture("toy-repository.trace.json")
    );
}

/// What:
///  Check anonymization keeps a rename's line counts and a deleted executable's mode.
/// Why:
///  The captured toy trace has a zero-count rename and a file-mode delete,
///  while the old unit case covers nonzero rename counts and executable deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(trace.commits[1].changes).toEqual([{ kind: 'rename', added: 1, deleted: 1, ... }, { kind: 'delete', mode: 'executable', deleted: 9, ... }]);
/// ```
#[test]
fn keeps_rename_line_counts_and_a_deleted_executable_mode() {
    let zero: String = "0".repeat(40);
    let a: String = "a".repeat(40);
    let b: String = "b".repeat(40);
    let c: String = "c".repeat(40);
    let d: String = "d".repeat(40);
    let log_text: String = [
        String::from("\u{1e}commit\u{0}"),
        format!("\n:000000 100644 {zero} {a} A\u{0}src/one.ts\u{0}"),
        format!(":100644 100755 {b} {c} M\u{0}bin/tool\u{0}"),
        String::from("3\t0\tsrc/one.ts\u{0}"),
        String::from("-\t-\tbin/tool\u{0}"),
        String::from("\u{1e}commit\u{0}"),
        format!("\n:100644 100644 {a} {d} R087\u{0}src/one.ts\u{0}src/two.ts\u{0}"),
        format!(":100755 000000 {c} {zero} D\u{0}bin/tool\u{0}"),
        String::from("1\t1\t\u{0}src/one.ts\u{0}src/two.ts\u{0}"),
        String::from("0\t9\tbin/tool\u{0}"),
        String::from("\u{1e}commit\u{0}"),
    ]
    .concat();
    let commits: Vec<ParsedCommit> =
        parse_commit_shape_log(&log_text).expect("the fixture log parses");
    let sizes: BlobSizes = HashMap::from([(a.clone(), 10), (c.clone(), 2_048), (d.clone(), 12)]);
    let trace: CommitShapeTrace =
        anonymize_commit_shapes(&commits, &sizes, "fixture").expect("every blob has a size");
    assert_eq!(trace.path_count, 3);
    let second_commit = trace.commits.get(1).expect("the second commit");
    let rename = second_commit.changes.first().expect("the rename change");
    assert_eq!(rename.kind, ShapeChangeKind::Rename);
    assert_eq!(rename.path, 2);
    assert_eq!(rename.from, Some(0));
    assert_eq!(rename.mode, ShapeMode::File);
    assert_eq!(rename.size, 12);
    assert_eq!(rename.added, 1);
    assert_eq!(rename.deleted, 1);
    let delete = second_commit.changes.get(1).expect("the delete change");
    assert_eq!(delete.kind, ShapeChangeKind::Delete);
    assert_eq!(delete.path, 1);
    assert_eq!(delete.mode, ShapeMode::Executable);
    assert_eq!(delete.size, 2_048);
    assert_eq!(delete.added, 0);
    assert_eq!(delete.deleted, 9);
}

/// What:
///  Check the missing-size rejection names the status that Git printed.
/// Why:
///  A trace must not silently record an absent size as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => anonymizeCommitShapes({ commits, blobSizes: new Map(), source })).toThrow(CommitShapeTraceError);
/// ```
#[test]
fn rejects_a_missing_blob_size() {
    let commits: Vec<ParsedCommit> =
        parse_commit_shape_log(&fixture("toy-repository.raw-log.input"))
            .expect("the toy log parses");
    let empty: BlobSizes = HashMap::new();
    let error = anonymize_commit_shapes(&commits, &empty, "fixture")
        .expect_err("an unknown blob size is rejected");
    assert_eq!(error.name(), "CommitShapeTraceError");
    assert_eq!(error.message(), "missing blob size for a A change");
}

/// What:
///  Check gitlinks record size zero without looking a blob up.
/// Why:
///  A submodule entry has no blob in the object database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(trace.commits[0].changes[0]).toMatchObject({ mode: 'gitlink', size: 0 });
/// ```
#[test]
fn records_gitlinks_without_a_blob_size() {
    let zero: String = "0".repeat(40);
    let oid: String = "e".repeat(40);
    let commits: Vec<ParsedCommit> = vec![ParsedCommit {
        changes: vec![ParsedChange {
            status: RawChangeStatus::A,
            src_mode: "000000".to_string(),
            dst_mode: "160000".to_string(),
            src_oid: zero,
            dst_oid: oid,
            path: "sub".to_string(),
            from_path: None,
            added: LineCount::Lines(0),
            deleted: 0,
        }],
    }];
    let trace: CommitShapeTrace = anonymize_commit_shapes(&commits, &HashMap::new(), "fixture")
        .expect("a gitlink has no blob");
    let change = trace
        .commits
        .first()
        .and_then(|commit| {
            return commit.changes.first();
        })
        .expect("one change");
    assert_eq!(change.mode, ShapeMode::Gitlink);
    assert_eq!(change.size, 0);
}

/// What:
///  Check the mode lookup and the unknown-mode rejection.
/// Why:
///  Symlinks are a recorded mode and directories are never tree entries Git stores as blobs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(shapeMode('120000')).toBe('symlink');
/// expect(() => shapeMode('040000')).toThrow(CommitShapeTraceError);
/// ```
#[test]
fn maps_symlinks_and_rejects_unknown_modes() {
    assert_eq!(shape_mode("120000"), Ok(ShapeMode::Symlink));
    assert_eq!(shape_mode("100644"), Ok(ShapeMode::File));
    assert_eq!(shape_mode("100755"), Ok(ShapeMode::Executable));
    assert_eq!(shape_mode("160000"), Ok(ShapeMode::Gitlink));
    let error = shape_mode("040000").expect_err("a tree mode is not a change mode");
    assert_eq!(error.message(), "unsupported tree mode 040000");
}

/// What:
///  Check the formatting of a trace with no commits.
/// Why:
///  The reference joins commit lines with commas,
///  which leaves a blank line between the empty bracket pair and its closing bracket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serializeCommitShapeTrace({ schemaVersion: 1, source: 'fixture', commitCount: 0, pathCount: 0, commits: [] });
/// ```
#[test]
fn keeps_the_empty_commit_list_layout() {
    let trace: CommitShapeTrace = CommitShapeTrace {
        schema_version: 1,
        source: "fixture".to_string(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
    let expected: String = [
        "{",
        "  \"schemaVersion\": 1,",
        "  \"source\": \"fixture\",",
        "  \"commitCount\": 0,",
        "  \"pathCount\": 0,",
        "  \"commits\": [",
        "",
        "  ]",
        "}",
        "",
    ]
    .join("\n");
    assert_eq!(serialize_commit_shape_trace(&trace), expected);
}
