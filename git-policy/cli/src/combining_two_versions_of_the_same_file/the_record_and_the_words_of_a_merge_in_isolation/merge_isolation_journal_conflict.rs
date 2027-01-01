//! What:
//!  The conflict part of a parked merge's intent record:
//!  its paths in hexadecimal,
//!  the pair of object names its last conflict was found on,
//!  and the marker that remembers that answer.
//! Why:
//!  A merge parked in the main checkout keeps its conflicted paths and the typed branch in the record,
//!  and a later command whose branch and target have not moved since the conflict answer asks nothing again.
//!  This is a file of its own so the intent record file stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const hex = encodeConflictPaths(paths); const parsed = decodeConflictPaths(record); rememberConflictCheck(record, typed, target);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::string_field;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records;
use serde_json::{
    Map,
    Value,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The conflicted paths of a parked merge as comma-separated hexadecimal bytes.
/// Why:
///  A path that is not text keeps every byte in the record.
pub(crate) fn encode_conflict_paths(paths: &[Vec<u8>]) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(paths.len());
    for path in paths {
        parts.push(path_bytes_in_records::hex_of_bytes(path.as_slice()));
    }
    return parts.join(",");
}

/// What:
///  Read the conflicted paths out of a record's map:
///  the outer absence is damage,
///  the inner absence is a record written before version 4.
/// Why:
///  Damage is refused instead of read as a merge with no conflict paths,
///  and an earlier record still reads as one that is not parked for a conflict.
pub(crate) fn decode_conflict_paths(map: &Map<String, Value>) -> Option<Option<Vec<Vec<u8>>>> {
    let Some(text) = string_field(map, "conflictPathsHex") else {
        return Some(None);
    };
    if text.is_empty() {
        return Some(None);
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for hex in text.split(',') {
        paths.push(path_bytes_in_records::bytes_of_hex(hex)?);
    }
    return Some(Some(paths));
}

/// What:
///  The sibling of a conflict record that says the branch and the target already tried.
/// Why:
///  A later command of a branch and a target that have not moved gets the same conflict answer,
///  so it asks `merge-tree` nothing and changes nothing until one of them moves.
pub(crate) fn conflict_check_marker(record: &Path) -> PathBuf {
    return record.with_extension("conflict-check");
}

/// What:
///  Remember the typed branch tip and the target head that gave a conflict.
/// Why:
///  A command whose branch and target are still those two need not work the conflict out again.
pub(crate) fn remember_conflict_check(
    record: &Path,
    typed_oid: &str,
    target_oid: &str,
) {
    let _written = replace_private_file_unsynced(
        conflict_check_marker(record).as_path(),
        format!("{typed_oid}\n{target_oid}\n").as_bytes(),
    );
}

/// What:
///  Whether the branch and the target are the two the record's last check already found in conflict.
/// Why:
///  It is the one test that keeps the working out off every command whose inputs did not move.
pub(crate) fn conflict_check_matches(
    record: &Path,
    typed_oid: &str,
    target_oid: &str,
) -> bool {
    let marker: PathBuf = conflict_check_marker(record);
    let Ok(bytes) = read_plain_file(marker.as_path(), SMALL_FILE_LIMIT) else {
        return false;
    };
    return bytes.as_slice() == format!("{typed_oid}\n{target_oid}\n").as_bytes();
}
