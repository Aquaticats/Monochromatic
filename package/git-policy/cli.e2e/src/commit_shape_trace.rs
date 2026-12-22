//! What:
//!  The anonymized commit-shape trace model:
//!  shapes with numeric path IDs,
//!  entry modes,
//!  sizes and line counts,
//!  and their one-commit-per-line JSON writer.
//! Why:
//!  A trace keeps only change shapes,
//!  so equal path IDs across commits preserve path overlap without storing paths or object IDs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-shape-trace-fixture.ts
//! export function anonymizeCommitShapes(input): CommitShapeTrace;
//! export function serializeCommitShapeTrace(trace: CommitShapeTrace): string;
//! ```

/// What:
///  `HashMap` assigns stable path IDs by first appearance.
/// Why:
///  A path's ID must stay the same in every commit and must disappear from the output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathIds = new Map<string, number>();
/// ```
use std::collections::HashMap;

/// What:
///  `Serialize` writes a change object in the exact field order of the captured trace JSON.
/// Why:
///  The committed trace and the miner fixtures are compared byte for byte,
///  so field order and the optional `from` key are part of the format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ kind, path, ...(from === undefined ? {} : { from }), mode, size, binary, added, deleted });
/// ```
use serde::Serialize;

/// What:
///  The parsed log model this module anonymizes.
/// Why:
///  Status and line counts select the recorded side and replayed kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ParsedChange, ParsedCommit } from './commit-shape-log-fixture.ts';
/// ```
use crate::commit_shape_log_parser::{
    LineCount,
    ParsedChange,
    ParsedCommit,
    RawChangeStatus,
};

/// What:
///  The blob-size lookup collected before anonymization.
/// Why:
///  Each recorded side must find its byte size or the trace is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlobSizes = ReadonlyMap<string, number>;
/// ```
use crate::commit_shape_blob_sizes::BlobSizes;

/// What:
///  The shared trace error type.
/// Why:
///  Unsupported modes and missing blob sizes use the captured rejection name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new CommitShapeTraceError(...);
/// ```
use crate::commit_shape_trace_error::CommitShapeTraceError;

/// What:
///  Change kind replayed by the container workload.
/// Why:
///  Copies replay as additions,
///  and type changes replay as modifications.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShapeChangeKind = 'add' | 'delete' | 'modify' | 'rename';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum ShapeChangeKind {
    /// A path was added or copied.
    #[serde(rename = "add")]
    Add,
    /// A path was deleted.
    #[serde(rename = "delete")]
    Delete,
    /// A path's content or mode changed.
    #[serde(rename = "modify")]
    Modify,
    /// A path was renamed.
    #[serde(rename = "rename")]
    Rename,
}

/// What:
///  Tree entry kind after the change (before it for deletions).
/// Why:
///  Git records four tree entry kinds and each replays differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShapeMode = 'executable' | 'file' | 'gitlink' | 'symlink';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum ShapeMode {
    /// A regular file with an executable mode.
    #[serde(rename = "executable")]
    Executable,
    /// A regular file without an executable mode.
    #[serde(rename = "file")]
    File,
    /// A submodule commit entry,
    ///  which has no blob size.
    #[serde(rename = "gitlink")]
    Gitlink,
    /// A symbolic link.
    #[serde(rename = "symlink")]
    Symlink,
}

/// What:
///  One anonymized path change.
/// Why:
///  The trace keeps the kind,
///  anonymous path IDs,
///  mode,
///  size and line counts without identifying data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShapeChange = { kind, path, from?, mode, size, binary, added, deleted };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ShapeChange {
    /// The replayed change kind.
    pub kind: ShapeChangeKind,
    /// The stable anonymous destination path ID.
    pub path: u64,
    /// The source path ID of a rename,
    ///  omitted when unchanged or absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<u64>,
    /// The entry kind on the recorded side.
    pub mode: ShapeMode,
    /// The blob byte size on the recorded side,
    ///  or `0` for a gitlink.
    pub size: i64,
    /// Whether numstat treated the change as binary.
    pub binary: bool,
    /// Added lines,
    ///  zero for binary changes.
    pub added: u64,
    /// Deleted lines,
    ///  zero for binary changes.
    pub deleted: u64,
}

/// What:
///  One anonymized commit.
/// Why:
///  The trace stores commits as an ordered list of their changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitShape = { changes: readonly ShapeChange[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CommitShape {
    /// Path changes in Git diff order.
    pub changes: Vec<ShapeChange>,
}

/// What:
///  A complete committed trace document.
/// Why:
///  The reader,
///  writer and miner share one typed representation of the tracked trace file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitShapeTrace = { schemaVersion: 1, source, commitCount, pathCount, commits };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommitShapeTrace {
    /// The trace schema revision,
    ///  always 1.
    pub schema_version: u64,
    /// Human-readable provenance without identifying data.
    pub source: String,
    /// Number of commits in `commits`.
    pub commit_count: u64,
    /// Number of distinct path IDs referenced by the trace.
    pub path_count: u64,
    /// Commits oldest first.
    pub commits: Vec<CommitShape>,
}

/// What:
///  Map a six-digit octal Git mode to a trace entry kind.
/// Why:
///  Modes Git does not store in trees must be refused instead of guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shapeMode(mode: string): ShapeMode;
/// ```
pub fn shape_mode(mode: &str) -> Result<ShapeMode, CommitShapeTraceError> {
    return match mode {
        "100644" => Ok(ShapeMode::File),
        "100755" => Ok(ShapeMode::Executable),
        "120000" => Ok(ShapeMode::Symlink),
        "160000" => Ok(ShapeMode::Gitlink),
        _ => Err(CommitShapeTraceError::new(format!(
            "unsupported tree mode {mode}"
        ))),
    };
}

/// What:
///  Map a raw status letter to the replayed trace change kind.
/// Why:
///  Copies count as additions and type changes count as modifications.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shapeKind(status: RawChangeStatus): ShapeChangeKind;
/// ```
fn shape_kind(status: RawChangeStatus) -> ShapeChangeKind {
    return match status {
        RawChangeStatus::A | RawChangeStatus::C => ShapeChangeKind::Add,
        RawChangeStatus::D => ShapeChangeKind::Delete,
        RawChangeStatus::M | RawChangeStatus::T => ShapeChangeKind::Modify,
        RawChangeStatus::R => ShapeChangeKind::Rename,
    };
}

/// What:
///  Return a path's stable numeric ID and assign the next one on first sight.
/// Why:
///  Equal files keep equal IDs across commits and the original path text leaves the output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathId(path: string): number;
/// ```
fn path_id(
    path: &str,
    path_ids: &mut HashMap<String, u64>,
) -> u64 {
    if let Some(known) = path_ids.get(path) {
        return *known;
    }
    let assigned: u64 = path_ids.len() as u64;
    path_ids.insert(path.to_string(), assigned);
    return assigned;
}

/// What:
///  Assign and return the source path ID of a rename,
///  or `None` for every other change.
/// Why:
///  A rename's source ID is assigned before its destination ID,
///  and the helper keeps the assignment out of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renameSourceId(change: ParsedChange, pathIds: Map<string, number>): number | undefined;
/// ```
fn rename_source_id(
    change: &ParsedChange,
    path_ids: &mut HashMap<String, u64>,
) -> Option<u64> {
    if change.status != RawChangeStatus::R {
        return None;
    }
    let source_path: &str = change.from_path.as_deref()?;
    return Some(path_id(source_path, path_ids));
}

/// What:
///  Record the size of the recorded side of one parsed change.
/// Why:
///  Gitlinks have no blob and every other mode needs the size the batch-check lookup found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const size = mode === 'gitlink' ? 0 : blobSizes.get(oid);
/// if (size === undefined) throw new CommitShapeTraceError(`missing blob size for a ${change.status} change`);
/// ```
fn recorded_size(
    change: &ParsedChange,
    mode: ShapeMode,
    deleted: bool,
    blob_sizes: &BlobSizes,
) -> Result<i64, CommitShapeTraceError> {
    if mode == ShapeMode::Gitlink {
        return Ok(0);
    }
    let oid: &str = if deleted {
        change.src_oid.as_str()
    } else {
        change.dst_oid.as_str()
    };
    let Some(size) = blob_sizes.get(oid) else {
        return Err(CommitShapeTraceError::new(format!(
            "missing blob size for a {} change",
            change.status.letter()
        )));
    };
    return Ok(*size);
}

/// What:
///  Anonymize parsed commits into a trace document.
/// Why:
///  Path IDs are assigned in first-appearance order,
///  so overlap survives while paths,
///  object IDs and messages do not enter the trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anonymizeCommitShapes({ commits, blobSizes, source }): CommitShapeTrace;
/// ```
pub fn anonymize_commit_shapes(
    commits: &[ParsedCommit],
    blob_sizes: &BlobSizes,
    source: &str,
) -> Result<CommitShapeTrace, CommitShapeTraceError> {
    let mut path_ids: HashMap<String, u64> = HashMap::new();
    let mut shapes: Vec<CommitShape> = Vec::new();
    for commit in commits {
        let mut changes: Vec<ShapeChange> = Vec::new();
        for change in &commit.changes {
            let deleted: bool = change.status == RawChangeStatus::D;
            let mode_text: &str = if deleted {
                change.src_mode.as_str()
            } else {
                change.dst_mode.as_str()
            };
            let mode: ShapeMode = shape_mode(mode_text)?;
            let size: i64 = recorded_size(change, mode, deleted, blob_sizes)?;
            let from: Option<u64> = rename_source_id(change, &mut path_ids);
            let path: u64 = path_id(&change.path, &mut path_ids);
            let binary: bool = change.added == LineCount::Binary;
            let added: u64 = if binary {
                0
            } else {
                match change.added {
                    LineCount::Lines(count) => count,
                    LineCount::Binary => 0,
                }
            };
            let deleted_lines: u64 = if binary { 0 } else { change.deleted };
            changes.push(ShapeChange {
                kind: shape_kind(change.status),
                path,
                from,
                mode,
                size,
                binary,
                added,
                deleted: deleted_lines,
            });
        }
        shapes.push(CommitShape {
            changes,
        });
    }
    let commit_count: u64 = shapes.len() as u64;
    let path_count: u64 = path_ids.len() as u64;
    return Ok(CommitShapeTrace {
        schema_version: 1,
        source: source.to_string(),
        commit_count,
        path_count,
        commits: shapes,
    });
}

/// What:
///  Serialize a trace with one commit per line so regenerated diffs stay reviewable.
/// Why:
///  The committed trace must round-trip byte for byte through the reader and this writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serializeCommitShapeTrace(trace): string;
/// ```
pub fn serialize_commit_shape_trace(trace: &CommitShapeTrace) -> String {
    let mut commit_lines: Vec<String> = Vec::new();
    for commit in &trace.commits {
        let line: String = serde_json::to_string(commit)
            .expect("a commit shape holds only strings, integers and booleans");
        commit_lines.push(format!("    {line}"));
    }
    let source: String = serde_json::to_string(&trace.source)
        .expect("a provenance string serializes as JSON text");
    let lines: [String; 9] = [
        "{".to_string(),
        format!("  \"schemaVersion\": {},", trace.schema_version),
        format!("  \"source\": {source},"),
        format!("  \"commitCount\": {},", trace.commit_count),
        format!("  \"pathCount\": {},", trace.path_count),
        "  \"commits\": [".to_string(),
        commit_lines.join(",\n"),
        "  ]".to_string(),
        "}".to_string(),
    ];
    return format!("{}\n", lines.join("\n"));
}

/// What:
///  Tests for anonymization and trace serialization.
/// Why:
///  The captured toy trace and the original model unit cases are checked here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // commit_shape_trace_tests.rs
/// ```
#[cfg(test)]
#[path = "commit_shape_trace_tests.rs"]
mod tests;
