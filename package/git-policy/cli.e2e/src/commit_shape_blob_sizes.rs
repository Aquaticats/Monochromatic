//! What:
//!  Collect the blob IDs whose sizes an anonymized trace needs,
//!  and parse `git cat-file --batch-check` sizes for them.
//! Why:
//!  The miner makes one batch-check call instead of one per change,
//!  and missing sizes must be refused before a trace loses a field.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function collectBlobOids(commits: readonly ParsedCommit[]): readonly string[];
//! export function parseBlobSizes(text: string): ReadonlyMap<string, number>;
//! ```

/// What:
///  `HashSet` tracks object IDs already collected while a `Vec` keeps first-appearance order.
/// Why:
///  A set alone has no order and a vector alone would make the miner quadratic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = new Set<string>();
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// What:
///  The parsed commit and line-count types this module reads.
/// Why:
///  Blob collection selects the recorded side of each parsed change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ParsedChange, ParsedCommit } from './commit-shape-log-fixture.ts';
/// ```
use crate::commit_shape_log_parser::{
    ParsedCommit,
    RawChangeStatus,
};

/// What:
///  The trace error this module raises on a malformed batch-check line.
/// Why:
///  Missing objects use the trace error name captured by the fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new CommitShapeTraceError(...);
/// ```
use crate::commit_shape_trace_error::CommitShapeTraceError;

/// What:
///  Byte size per blob object ID.
/// Why:
///  The trace model looks up the size of each recorded side by its object ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blobSizes = new Map<string, number>();
/// ```
pub type BlobSizes = HashMap<String, i64>;

/// What:
///  Report whether an object ID names no object,
///  which Git writes as all zeroes.
/// Why:
///  Additions and deletions carry the zero ID on their absent side,
///  and that side has no blob to size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isZeroOid(oid: string): boolean { return oid.replaceAll('0', '') === ''; }
/// ```
fn is_zero_oid(oid: &str) -> bool {
    return oid.bytes().all(is_zero_byte);
}

/// What:
///  Report whether one byte is the digit `0`.
/// Why:
///  The zero object ID check needs a named predicate so no closure is passed to `all`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isZeroByte(byte: number): boolean { return byte === 0x30; }
/// ```
fn is_zero_byte(byte: u8) -> bool {
    return byte == b'0';
}

/// What:
///  List unique blob IDs whose sizes the trace needs,
///  in first-appearance order.
/// Why:
///  The miner sends this list to one `git cat-file --batch-check` call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectBlobOids(commits: readonly ParsedCommit[]): readonly string[];
/// ```
pub fn collect_blob_oids(commits: &[ParsedCommit]) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut ordered: Vec<String> = Vec::new();
    for commit in commits {
        for change in &commit.changes {
            let deleted: bool = change.status == RawChangeStatus::D;
            let oid: &str = if deleted {
                change.src_oid.as_str()
            } else {
                change.dst_oid.as_str()
            };
            let mode: &str = if deleted {
                change.src_mode.as_str()
            } else {
                change.dst_mode.as_str()
            };
            if is_zero_oid(oid) || mode == "160000" {
                continue;
            }
            if seen.insert(oid.to_string()) {
                ordered.push(oid.to_string());
            }
        }
    }
    return ordered;
}

/// What:
///  Parse `git cat-file --batch-check='%(objectname) %(objectsize)'` output.
/// Why:
///  A missing object line has no numeric size,
///  and a trace must not record an unknown size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseBlobSizes(text: string): ReadonlyMap<string, number>;
/// ```
pub fn parse_blob_sizes(text: &str) -> Result<BlobSizes, CommitShapeTraceError> {
    let mut sizes: BlobSizes = HashMap::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let mut fields = line.split(' ');
        let oid: &str = fields.next().unwrap_or("");
        let size_field: &str = fields.next().unwrap_or("");
        let Some(size) = crate::commit_shape_js_number::safe_integer_from_text(size_field) else {
            return Err(CommitShapeTraceError::new(format!(
                "batch-check line has no size: {line}"
            )));
        };
        sizes.insert(oid.to_string(), size);
    }
    return Ok(sizes);
}

/// What:
///  Tests for blob ID collection and batch-check parsing.
/// Why:
///  The captured blob fixtures and the missing-object rejection are checked here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // commit_shape_blob_sizes_tests.rs
/// ```
#[cfg(test)]
#[path = "commit_shape_blob_sizes_tests.rs"]
mod tests;
