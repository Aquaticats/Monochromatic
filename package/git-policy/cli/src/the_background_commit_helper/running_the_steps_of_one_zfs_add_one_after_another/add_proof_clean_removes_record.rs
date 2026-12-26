//! What:
//!  The record of what the fill's clean is about to remove from the clone.
//! Why:
//!  An add cut off after its clean must be shown untouched,
//!  and an empty folder the clean removed stands in no other record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! publishCleanRemoves(home, slot, nonce, paths); const removed = readCleanRemoves(home, slot, nonce);
//! ```

/// Import the bound of a change record.
/// What:
///  `CHANGES_RECORD_LIMIT` is the most bytes a record of changes may take.
/// Why:
///  This record lists paths as those do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHANGES_RECORD_LIMIT } from './add_proof_origin_records';
/// ```
use super::add_proof_origin_records::CHANGES_RECORD_LIMIT;
/// Import the record's file name.
/// What:
///  `clean_removes_name` is the file name of one slot's record.
/// Why:
///  The fill writes it and the comparison reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleanRemovesName } from './unfinished_add_record_names';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::clean_removes_name;
/// Import the add's nonce.
/// What:
///  `RequestNonce` is the random text one add is known by.
/// Why:
///  A record of another add explains nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RequestNonce } from './request_nonce';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
/// Import the hexadecimal text of bytes and its reverse.
/// What:
///  Each byte as two digits.
/// Why:
///  A path may hold any byte,
///  and one line holds one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bytesAsHexadecimal, hexadecimalAsBytes } from './binding_encoding';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
    bytes_as_hexadecimal,
    hexadecimal_as_bytes,
};
/// Import the reading of one plain file.
/// What:
///  `read_regular_file` reads up to a bound and refuses a link.
/// Why:
///  A missing record is told from a damaged one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRegularFile } from './a_record_read_with_the_reason_it_was_refused';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
/// Import the writing of one private file.
/// What:
///  `replace_private_file` puts the whole content in place at once.
/// Why:
///  A reader never sees half a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replacePrivateFile } from './private_storage_replacing_a_record';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
/// Import a set that keeps its order.
/// What:
///  `BTreeSet` holds each value once,
///  sorted.
/// Why:
///  A resumed fill adds to the list without repeating a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Set.
/// ```
use std::collections::BTreeSet;
/// Import borrowed and owned paths.
/// What:
///  `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///  The record is a file below the record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Write down what the fill's clean is about to take from the clone,
///  beside what an earlier run of the same add wrote down.
/// Why:
///  The comparison of an add cut off after its clean must know that the wrapper removed those paths.
///  An empty folder stands in no other record.
///  A resumed fill cleans again and finds them gone,
///  so the earlier list is kept.
///
/// # Errors
/// The record cannot be read or written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishCleanRemoves(home: string, slot: string, nonce: string, paths: Buffer[]): void;
/// ```
pub(crate) fn publish_clean_removes(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    paths: &[Vec<u8>],
) -> Result<(), String> {
    // What: a `BTreeSet` holds each value once, in order; `.collect()` pours the list into it.
    // Why:  The two lists share most of their paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all = new Set([...readCleanRemoves(home, slot, nonce), ...paths]);
    // ```
    let mut all: BTreeSet<Vec<u8>> = read_clean_removes(home, slot, nonce)?.into_iter().collect();
    for removed in paths {
        all.insert(removed.clone());
    }
    let mut text: String = format!("nonce={}\n", nonce.as_str());
    for removed in all {
        text.push_str(format!("absent={}\n", bytes_as_hexadecimal(removed.as_slice())).as_str());
    }
    let path: PathBuf = home.join(clean_removes_name(slot));
    return match replace_private_file(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the record of what the clean removes {} cannot be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  The paths the fill's clean was about to take,
///  none where no record of this add stands.
/// Why:
///  The comparison lets exactly these be absent.
///
/// # Errors
/// The record stands and cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCleanRemoves(home: string, slot: string, nonce: string): Buffer[];
/// ```
pub(crate) fn read_clean_removes(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Result<Vec<Vec<u8>>, String> {
    let path: PathBuf = home.join(clean_removes_name(slot));
    let bytes: Vec<u8> = match read_regular_file(path.as_path(), CHANGES_RECORD_LIMIT) {
        Ok(found) => found,
        Err(ReadRefusal::Missing) => return Ok(Vec::new()),
        Err(refusal) => {
            return Err(format!(
                "the record of what the clean removes {} cannot be read ({refusal:?})",
                path.display()
            ));
        }
    };
    let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(bytes.as_slice());
    let mut lines: std::str::Lines<'_> = text.lines();
    // The first line names the add; a record of another add lets nothing be absent.
    if lines.next() != Some(format!("nonce={}", nonce.as_str()).as_str()) {
        return Ok(Vec::new());
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for line in lines {
        let Some(removed) = line.strip_prefix("absent=").and_then(hexadecimal_as_bytes) else {
            return Err(format!(
                "the record of what the clean removes {} holds a line that names no path",
                path.display()
            ));
        };
        paths.push(removed);
    }
    return Ok(paths);
}
