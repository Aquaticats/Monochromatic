//! What:
//!  The text of a claim file,
//!  the record it decodes to and the numbered generations of a claim series.
//! Why:
//!  A claim file records whether its owner gave the item back or names a process by id,
//!  birth and PID namespace.
//!  The series is a set of `<prefix>.<generation>` files whose numbers are canonical safe integers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { encodeClaimRecord, decodeClaimRecord, claimPath, listGenerations } from './claim-record.ts';
//! ```

/// Import the typed system error.
use crate::claim_identity_errors::SystemError;
/// Import canonical safe digit parsing.
use crate::claim_identity_number_text::number_from_digits;
/// Import the shared filesystem reader.
use crate::claim_identity_proc_files::{
    ProcFiles,
    SYSTEM_PROC_FILES,
};
/// Import serde so the record matches the fixture JSON shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimRecord = ReleasedRecord | OwnedRecord;
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import owned strings and borrowed input paths.
use std::path::Path;

/// What:
///  First line of every claim file.
/// Why:
///  Decoding accepts only this header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimHeader = 'cargo-mutants owner-claim v1';
/// ```
const CLAIM_HEADER: &str = "cargo-mutants owner-claim v1";

/// What:
///  Second line of a released claim.
/// Why:
///  It marks a claim whose owner gave the item back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const releasedLine = 'released';
/// ```
const RELEASED_LINE: &str = "released";

/// What:
///  Text standing for no recorded namespace.
/// Why:
///  An owned claim with unknown namespace writes this marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noNamespaceText = '-';
/// ```
const NO_NAMESPACE_TEXT: &str = "-";

/// What:
///  The record a claim file holds.
/// Why:
///  Released claims are terminal tombstones while owned claims name one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimRecord = { kind: 'released' } | { kind: 'owned'; pid: number; birth: string; namespace?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ClaimRecord {
    /// The owner gave the item back.
    Released,
    /// A process owns the item.
    Owned {
        /// Owner process id counted in its namespace.
        pid: u64,
        /// Owner birth text,
        /// start ticks and boot.
        birth: String,
        /// Owner PID namespace,
        /// absent when unknown or `-` in text.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        namespace: Option<String>,
    },
}

/// What:
///  Either a decoded record or the sentinel for text that is not a claim.
/// Why:
///  Callers distinguish malformed text from a valid record without exceptions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ClaimRecord | typeof notAClaim;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimRecordLookup {
    /// A valid claim record.
    Record {
        /// The decoded record.
        record: ClaimRecord,
    },
    /// The sentinel `notAClaim`.
    NotAClaim,
}

/// What:
///  The input of `claimPath`.
/// Why:
///  The path is built from directory,
///  series prefix and generation number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { directory: string; prefix: string; generation: number };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ClaimPathInput<'a> {
    /// Directory holding the claim files.
    pub directory: &'a str,
    /// Series name before the dot.
    pub prefix: &'a str,
    /// Generation number after the dot.
    pub generation: u64,
}

/// What:
///  The input of `listGenerations`.
/// Why:
///  A listing names one directory and the series prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { directory: string; prefix: string };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ListGenerationsInput<'a> {
    /// Directory holding the claim files.
    pub directory: &'a str,
    /// Series prefix before the dot.
    pub prefix: &'a str,
}

/// What:
///  Encodes one record as the claim file text.
/// Why:
///  The caller writes one exact spell of header,
///  owner fields or released line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeClaimRecord(record: ClaimRecord): string;
/// ```
pub fn encode_claim_record(record: &ClaimRecord) -> String {
    return match record {
        ClaimRecord::Released => format!("{CLAIM_HEADER}\n{RELEASED_LINE}\n"),
        ClaimRecord::Owned {
            pid,
            birth,
            namespace,
        } => {
            let namespace_text: &str = match namespace {
                Some(value) => value.as_str(),
                None => NO_NAMESPACE_TEXT,
            };
            format!("{CLAIM_HEADER}\npid={pid}\nbirth={birth}\nnamespace={namespace_text}\n")
        }
    };
}

/// What:
///  Returns the text after a line prefix or nothing when the line starts otherwise.
/// Why:
///  Each claim field is read by stripping its exact label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valueAfter({ line, label }): string | typeof notAClaim;
/// ```
fn value_after<'line>(
    line: &'line str,
    label: &str,
) -> Option<&'line str> {
    return line.strip_prefix(label);
}

/// What:
///  Decodes claim file text into a record or `notAClaim`.
/// Why:
///  A record decides whether a command may treat another owner as released or owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeClaimRecord(text: string): ClaimRecord | typeof notAClaim;
/// ```
pub fn decode_claim_record(text: &str) -> ClaimRecordLookup {
    let lines: Vec<&str> = text.split('\n').collect();
    let header: &str = match lines.first() {
        Some(line) => line,
        None => return ClaimRecordLookup::NotAClaim,
    };
    if header != CLAIM_HEADER {
        return ClaimRecordLookup::NotAClaim;
    }
    let second: Option<&str> = lines.get(1).copied();
    if second == Some(RELEASED_LINE) {
        return ClaimRecordLookup::Record {
            record: ClaimRecord::Released,
        };
    }
    let pid_text: Option<&str> = value_after(second.unwrap_or(""), "pid=");
    let pid: Option<u64> = match pid_text {
        Some(digits) => number_from_digits(digits),
        None => None,
    };
    let birth: Option<&str> = value_after(lines.get(2).copied().unwrap_or(""), "birth=");
    let namespace: Option<&str> = value_after(lines.get(3).copied().unwrap_or(""), "namespace=");
    let found_pid: u64 = match pid {
        Some(value) if value != 0 => value,
        _ => return ClaimRecordLookup::NotAClaim,
    };
    let found_birth: &str = match birth {
        Some(value) if !value.is_empty() => value,
        _ => return ClaimRecordLookup::NotAClaim,
    };
    let found_namespace: &str = match namespace {
        Some(value) => value,
        None => return ClaimRecordLookup::NotAClaim,
    };
    let stored_namespace: Option<String> = if found_namespace == NO_NAMESPACE_TEXT {
        None
    } else {
        Some(found_namespace.to_string())
    };
    return ClaimRecordLookup::Record {
        record: ClaimRecord::Owned {
            pid: found_pid,
            birth: found_birth.to_string(),
            namespace: stored_namespace,
        },
    };
}

/// What:
///  Normalizes one joined POSIX path the way Node `path.join` does.
/// Why:
///  Claim paths remove dot segments,
///  repeated slashes and parent steps while preserving a leading root or relative parents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.posix.join(directory, `${prefix}.${generation}`);
/// ```
fn normalize_posix_path(joined: &str) -> String {
    let absolute: bool = joined.starts_with('/');
    let mut parts: Vec<&str> = Vec::<&str>::new();
    for part in joined.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            if let Some(last) = parts.last()
                && *last != ".."
            {
                let _removed: Option<&str> = parts.pop();
                continue;
            }
            if !absolute {
                parts.push(part);
            }
            continue;
        }
        parts.push(part);
    }
    if absolute {
        return format!("/{}", parts.join("/"));
    }
    if parts.is_empty() {
        return String::from(".");
    }
    return parts.join("/");
}

/// What:
///  Builds the path of one claim generation.
/// Why:
///  Claim files live beside their series under `<prefix>.<generation>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function claimPath({ directory, prefix, generation }): string;
/// ```
pub fn claim_path(input: &ClaimPathInput<'_>) -> String {
    let name: String = format!("{}.{}", input.prefix, input.generation);
    let joined: String = if input.directory.is_empty() {
        name
    } else {
        format!("{}/{}", input.directory, name)
    };
    return normalize_posix_path(joined.as_str());
}

/// What:
///  Every generation of one series in a directory,
///  ascending.
/// Why:
///  Readers find the newest claim and remove older ones by generation order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listGenerations({ directory, prefix }): Promise<readonly number[]>;
/// ```
pub fn list_generations_with(
    input: &ListGenerationsInput<'_>,
    files: &dyn ProcFiles,
) -> Result<Vec<u64>, SystemError> {
    let names: Vec<String> = files.read_dir(Path::new(input.directory))?;
    let start: String = format!("{}.", input.prefix);
    let mut found: Vec<u64> = Vec::<u64>::new();
    for name in names {
        let Some(digits) = name.strip_prefix(start.as_str()) else {
            continue;
        };
        if let Some(generation) = number_from_digits(digits) {
            found.push(generation);
        }
    }
    found.sort_unstable();
    return Ok(found);
}

/// What:
///  Lists generations through the production filesystem reader.
/// Why:
///  Production callers pass only the directory and prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await listGenerations({ directory, prefix });
/// ```
pub fn list_generations(input: &ListGenerationsInput<'_>) -> Result<Vec<u64>, SystemError> {
    return list_generations_with(input, &SYSTEM_PROC_FILES);
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "claim_identity_record_tests.rs"]
mod tests;
