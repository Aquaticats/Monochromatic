//! What:
//!  The parser for `git log --raw --numstat -z` text:
//!  NUL-separated tokens per commit become change records in emission order.
//! Why:
//!  The host-side trace miner feeds it real Git output and the negative controls feed it constructed samples,
//!  so every rejection names the offending token.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-shape-log-fixture.ts
//! export function parseCommitShapeLog(text: string): readonly ParsedCommit[];
//! ```

/// What:
///  `fmt` supplies the `Display` trait implementations for this module's error and count types.
/// Why:
///  Errors and values can be printed in test diagnostics without a separate helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import needed: toString is built in.
/// ```
use std::fmt;

/// What:
///  `Serialize` and `Serializer` from serde write the parsed records in the fixture JSON shape.
/// Why:
///  The TypeScript captured `JSON.stringify` outputs are the durable oracle,
///  so fields and their order must serialize identically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(parsed) and JSON.stringify(value, null, 2).
/// ```
use serde::{
    Serialize,
    Serializer,
};

/// What:
///  The separator Git emits before each commit record from `--format=%x1ecommit`.
/// Why:
///  Splitting on it recovers one record per commit,
///  and the empty record after a trailing separator is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMIT_RECORD_SEPARATOR = '\u001E';
/// ```
pub const COMMIT_RECORD_SEPARATOR: char = '\u{001e}';

/// What:
///  The raw diff status letters this parser keeps.
/// Why:
///  Each letter selects the recorded side,
///  the replayed shape kind and whether a rename or copy carries a source path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawChangeStatus = 'A' | 'C' | 'D' | 'M' | 'R' | 'T';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum RawChangeStatus {
    /// `A`:
    ///  a path was added.
    #[serde(rename = "A")]
    A,
    /// `C`:
    ///  a copy records the new path and the source path.
    #[serde(rename = "C")]
    C,
    /// `D`:
    ///  a path was deleted and its pre-image is recorded.
    #[serde(rename = "D")]
    D,
    /// `M`:
    ///  a path was modified in place.
    #[serde(rename = "M")]
    M,
    /// `R`:
    ///  a rename records the new path and the source path.
    #[serde(rename = "R")]
    R,
    /// `T`:
    ///  a type change is replayed as a modification.
    #[serde(rename = "T")]
    T,
}

/// What:
///  The letter Git printed for a raw change status.
/// Why:
///  Error messages and trace provenance print the raw status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statusLetter(status: RawChangeStatus): string;
/// ```
impl RawChangeStatus {
    /// What:
    ///  Return the one-letter spelling of this status.
    /// Why:
    ///  The missing-size error names the status that Git emitted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return status;
    /// ```
    pub fn letter(self) -> &'static str {
        return match self {
            RawChangeStatus::A => "A",
            RawChangeStatus::C => "C",
            RawChangeStatus::D => "D",
            RawChangeStatus::M => "M",
            RawChangeStatus::R => "R",
            RawChangeStatus::T => "T",
        };
    }
}

/// What:
///  A numstat line count,
///  either a number of lines or Git's `binary` marker (`-`).
/// Why:
///  The trace model needs to know both the count and whether numstat treated the change as binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LineCount = number | 'binary';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineCount {
    /// A decimal count of lines.
    Lines(
        /// The non-negative decimal count.
        u64,
    ),
    /// Git printed `-`,
    ///  meaning numstat treated the change as binary.
    Binary,
}

/// What:
///  Serialize a line count as either a JSON number or the string `binary`.
/// Why:
///  The captured parsed JSON fixture stores binary changes as `"added": "binary"`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ added: count });
/// ```
impl Serialize for LineCount {
    /// What:
    ///  Write the number directly or the literal string `binary`.
    /// Why:
    ///  An untagged derived enum would not produce the exact captured JSON shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// serializer.serialize_number(n) or serializer.serialize_str('binary');
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        return match self {
            LineCount::Lines(count) => serializer.serialize_u64(*count),
            LineCount::Binary => serializer.serialize_str("binary"),
        };
    }
}

/// What:
///  One path change of one commit before anonymization,
///  keeping real paths and object IDs.
/// Why:
///  The parser and trace model stay pure,
///  so the miner can collect blob sizes and then drop identifying data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedChange = { status, srcMode, dstMode, srcOid, dstOid, path, fromPath?, added, deleted };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ParsedChange {
    /// The raw status letter without its similarity score.
    pub status: RawChangeStatus,
    /// The octal mode before the change,
    ///  `000000` for additions.
    #[serde(rename = "srcMode")]
    pub src_mode: String,
    /// The octal mode after the change,
    ///  `000000` for deletions.
    #[serde(rename = "dstMode")]
    pub dst_mode: String,
    /// The blob ID before the change,
    ///  all zeroes for additions.
    #[serde(rename = "srcOid")]
    pub src_oid: String,
    /// The blob ID after the change,
    ///  all zeroes for deletions.
    #[serde(rename = "dstOid")]
    pub dst_oid: String,
    /// The destination path,
    ///  or the deleted path for a deletion.
    pub path: String,
    /// The source path of a rename or copy.
    #[serde(rename = "fromPath", skip_serializing_if = "Option::is_none")]
    pub from_path: Option<String>,
    /// Added line count,
    ///  or `Binary` when numstat printed `-`.
    pub added: LineCount,
    /// Deleted line count,
    ///  zero for binary changes.
    pub deleted: u64,
}

/// What:
///  One parsed non-merge commit's changes in diff order.
/// Why:
///  The miner needs one commit grouping per Git record to anonymize and count commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedCommit = { changes: readonly ParsedChange[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ParsedCommit {
    /// Changes against the commit's first parent in Git emission order.
    pub changes: Vec<ParsedChange>,
}

/// What:
///  Git log text did not match the expected `--raw --numstat -z` layout.
/// Why:
///  Malformed,
///  truncated or unpaired records must be refused rather than silently dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CommitShapeLogError extends Error {}
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommitShapeLogError {
    /// The reason and offending token text.
    message: String,
}

/// What:
///  Build and describe a parser rejection.
/// Why:
///  Fixtures pin the error name and message,
///  so construction and access stay in one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new CommitShapeLogError(message);
/// ```
impl CommitShapeLogError {
    /// What:
    ///  Create a rejection carrying its message.
    /// Why:
    ///  The parser's internal helpers return this error with token context.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function error(message: string): CommitShapeLogError { return new CommitShapeLogError(message); }
    /// ```
    fn new(message: String) -> CommitShapeLogError {
        return CommitShapeLogError {
            message,
        };
    }

    /// What:
    ///  The error name captured by the TypeScript fixtures.
    /// Why:
    ///  Comparison tests and the CLI print the same name as Node raised.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return "CommitShapeLogError";
    }

    /// What:
    ///  The error message captured by the TypeScript fixtures.
    /// Why:
    ///  The parser tests compare it byte for byte with each rejection fixture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.message;
    /// ```
    pub fn message(&self) -> &str {
        return &self.message;
    }
}

/// What:
///  Print only the rejection message.
/// Why:
///  The CLI adds the error name beside it,
///  matching the fixture split into `name` and `message`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
impl fmt::Display for CommitShapeLogError {
    /// What:
    ///  Write the stored reason.
    /// Why:
    ///  `Error` displays use the message field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(this.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(&self.message);
    }
}

/// What:
///  The five fields of one raw record header before paths are read.
/// Why:
///  Separating the header keeps path pairing and status validation independent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawHeader = Omit<RawRecord, 'path' | 'fromPath'>;
/// ```
struct RawHeader {
    /// The raw status letter.
    status: RawChangeStatus,
    /// The mode before the change.
    src_mode: String,
    /// The mode after the change.
    dst_mode: String,
    /// The blob ID before the change.
    src_oid: String,
    /// The blob ID after the change.
    dst_oid: String,
}

/// What:
///  One raw record after its path tokens were read.
/// Why:
///  Numstat records are paired against raw records by destination path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawRecord = Omit<ParsedChange, 'added' | 'deleted'>;
/// ```
struct RawRecord {
    /// The parsed header fields.
    header: RawHeader,
    /// The destination path,
    ///  or the deleted path.
    path: String,
    /// The source path for renames and copies.
    from_path: Option<String>,
}

/// What:
///  One numstat record waiting to pair with a raw record.
/// Why:
///  Raw and numstat records arrive in separate blocks of one commit record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NumstatRecord = { path, added, deleted };
/// ```
struct NumstatRecord {
    /// The destination path.
    path: String,
    /// The added line count or binary marker.
    added: LineCount,
    /// The deleted line count,
    ///  zero for binary changes.
    deleted: u64,
}

/// What:
///  Parse one raw record header starting with a colon.
/// Why:
///  Git's five header fields and status letter are validated before its path tokens are consumed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRawHeader(token: string): RawHeader;
/// ```
fn parse_raw_header(token: &str) -> Result<RawHeader, CommitShapeLogError> {
    let body: &str = token.strip_prefix(':').unwrap_or(token);
    let fields: Vec<&str> = body.split(' ').collect();
    if fields.len() != 5 {
        return Err(CommitShapeLogError::new(format!(
            "raw header has {} fields: {token}",
            fields.len()
        )));
    }
    let src_mode: &str = fields.first().copied().unwrap_or("");
    let dst_mode: &str = fields.get(1).copied().unwrap_or("");
    let src_oid: &str = fields.get(2).copied().unwrap_or("");
    let dst_oid: &str = fields.get(3).copied().unwrap_or("");
    let status_field: &str = fields.get(4).copied().unwrap_or("");
    let status: RawChangeStatus = match status_field.chars().next() {
        Some('A') => RawChangeStatus::A,
        Some('C') => RawChangeStatus::C,
        Some('D') => RawChangeStatus::D,
        Some('M') => RawChangeStatus::M,
        Some('R') => RawChangeStatus::R,
        Some('T') => RawChangeStatus::T,
        _ => {
            return Err(CommitShapeLogError::new(format!(
                "unknown raw status {status_field}"
            )));
        }
    };
    return Ok(RawHeader {
        status,
        src_mode: src_mode.to_string(),
        dst_mode: dst_mode.to_string(),
        src_oid: src_oid.to_string(),
        dst_oid: dst_oid.to_string(),
    });
}

/// What:
///  Parse one numstat count field through the JavaScript number rules.
/// Why:
///  Git prints decimal counts or `-`,
///  and malformed counts must be rejected with the field text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCount(field: string): number | 'binary';
/// ```
fn parse_count(field: &str) -> Result<LineCount, CommitShapeLogError> {
    if field == "-" {
        return Ok(LineCount::Binary);
    }
    let Some(count) = crate::commit_shape_js_number::count_from_text(field) else {
        return Err(CommitShapeLogError::new(format!(
            "numstat count is not a count: {field}"
        )));
    };
    return Ok(LineCount::Lines(count));
}

/// What:
///  Split one commit record's NUL-separated tokens into raw and numstat records.
/// Why:
///  Git emits all raw records first and all numstat records second,
///  and each record consumes one to three tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitRecords(tokens: readonly string[]): { raws, numstats };
/// ```
fn split_records(
    tokens: &[&str],
) -> Result<(Vec<RawRecord>, Vec<NumstatRecord>), CommitShapeLogError> {
    let mut raws: Vec<RawRecord> = Vec::new();
    let mut numstats: Vec<NumstatRecord> = Vec::new();
    let mut cursor: usize = 0;
    while cursor < tokens.len() {
        let emitted: &str = tokens.get(cursor).copied().unwrap_or("");
        let token: &str = emitted.strip_prefix('\n').unwrap_or(emitted);
        cursor += 1;
        if token.is_empty() {
            continue;
        }
        if token.starts_with(':') {
            let header: RawHeader = parse_raw_header(token)?;
            let two_paths: bool = matches!(header.status, RawChangeStatus::R | RawChangeStatus::C);
            let first_path: Option<&str> = tokens.get(cursor).copied();
            let second_path: Option<&str> = if two_paths {
                tokens.get(cursor + 1).copied()
            } else {
                None
            };
            if first_path.is_none() || (two_paths && second_path.is_none()) {
                return Err(CommitShapeLogError::new(format!(
                    "raw record truncated after {token}"
                )));
            }
            cursor += if two_paths { 2 } else { 1 };
            if two_paths {
                raws.push(RawRecord {
                    header,
                    path: second_path.unwrap_or("").to_string(),
                    from_path: Some(first_path.unwrap_or("").to_string()),
                });
            } else {
                raws.push(RawRecord {
                    header,
                    path: first_path.unwrap_or("").to_string(),
                    from_path: None,
                });
            }
            continue;
        }
        let mut fields = token.split('\t');
        let added_field: &str = fields.next().unwrap_or("");
        let deleted_field: &str = fields.next().unwrap_or("");
        let path_field: Option<&str> = fields.next();
        let Some(path_field_value) = path_field else {
            return Err(CommitShapeLogError::new(format!(
                "numstat record malformed: {token}"
            )));
        };
        let deleted_count: LineCount = parse_count(deleted_field)?;
        let resolved_path: Option<String> = if path_field_value.is_empty() {
            tokens.get(cursor + 1).map(ToString::to_string)
        } else {
            Some(path_field_value.to_string())
        };
        let Some(numstat_path) = resolved_path else {
            return Err(CommitShapeLogError::new(format!(
                "numstat rename record truncated: {token}"
            )));
        };
        cursor += if path_field_value.is_empty() { 2 } else { 0 };
        let added: LineCount = parse_count(added_field)?;
        let deleted: u64 = match deleted_count {
            LineCount::Binary => 0,
            LineCount::Lines(count) => count,
        };
        numstats.push(NumstatRecord {
            path: numstat_path,
            added,
            deleted,
        });
    }
    return Ok((raws, numstats));
}

/// What:
///  Parse complete `git log -z --format=%x1ecommit --raw --numstat --no-abbrev -M` output.
/// Why:
///  The miner and its tests read real Git output through this entry point,
///  rejecting marker mismatches,
///  unpaired records and malformed counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCommitShapeLog(text: string): readonly ParsedCommit[];
/// ```
pub fn parse_commit_shape_log(text: &str) -> Result<Vec<ParsedCommit>, CommitShapeLogError> {
    let mut commits: Vec<ParsedCommit> = Vec::new();
    for record in text.split(COMMIT_RECORD_SEPARATOR) {
        if record.is_empty() {
            continue;
        }
        let mut record_parts = record.split('\0');
        let marker: &str = record_parts.next().unwrap_or("");
        if marker != "commit" {
            return Err(CommitShapeLogError::new(format!(
                "commit record starts with {marker}"
            )));
        }
        let tokens: Vec<&str> = record_parts.collect();
        let (raws, numstats) = split_records(&tokens)?;
        if raws.len() != numstats.len() {
            return Err(CommitShapeLogError::new(format!(
                "raw has {} records, numstat {}",
                raws.len(),
                numstats.len()
            )));
        }
        let mut changes: Vec<ParsedChange> = Vec::new();
        for (index, raw) in raws.iter().enumerate() {
            let Some(numstat) = numstats.get(index) else {
                return Err(CommitShapeLogError::new(format!(
                    "raw has {} records, numstat {}",
                    raws.len(),
                    numstats.len()
                )));
            };
            if numstat.path != raw.path {
                return Err(CommitShapeLogError::new(format!(
                    "numstat path {} does not pair with {}",
                    numstat.path, raw.path
                )));
            }
            changes.push(ParsedChange {
                status: raw.header.status,
                src_mode: raw.header.src_mode.clone(),
                dst_mode: raw.header.dst_mode.clone(),
                src_oid: raw.header.src_oid.clone(),
                dst_oid: raw.header.dst_oid.clone(),
                path: raw.path.clone(),
                from_path: raw.from_path.clone(),
                added: numstat.added,
                deleted: numstat.deleted,
            });
        }
        commits.push(ParsedCommit {
            changes,
        });
    }
    return Ok(commits);
}

/// What:
///  Tests for the Git log parser.
/// Why:
///  The captured parsed fixture and each rejection fixture are checked here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // commit_shape_log_parser_tests.rs
/// ```
#[cfg(test)]
#[path = "commit_shape_log_parser_tests.rs"]
mod tests;
