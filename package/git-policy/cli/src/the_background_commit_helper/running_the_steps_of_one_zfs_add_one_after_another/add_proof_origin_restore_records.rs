//! What:
//!  The restore change record of one fill.
//! Why:
//!  The rollback compares an interrupted clone with a fresh clone of the origin snapshot,
//!  and only paths the add's own records explain may differ.
//!  A record that is missing,
//!  damaged,
//!  belongs to another add or has an older format explains nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const restore = readRestoreChanges(home, slot, nonce);
//! ```

use super::add_proof_origin_records::{
    CHANGES_FORMAT,
    CHANGES_RECORD_LIMIT,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::restore_changes_name;
/// Import the name of the record of what the clean removes.
/// What:
///  `clean_removes_name` is the file name of one slot's record.
/// Why:
///  The fill writes it and the comparison reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleanRemovesName } from './add_capture_store';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::clean_removes_name;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::PENDING_INDEX_NAME;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
    bytes_as_hexadecimal,
    hexadecimal_as_bytes,
};
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::read_worktree_index;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::StoredStat;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::path::{
    Path,
    PathBuf,
};

/// One path the restore wrote,
/// with the stat data Git recorded for it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RestoredPath {
    /// The path below the clone root,
    /// `/` separated.
    pub(crate) path: Vec<u8>,
    /// The stat fields the index recorded when Git wrote the file.
    pub(crate) stored: StoredStat,
}

/// What a restore record says the restore changed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RestoreChanges {
    /// Paths the restore removed or cleaned,
    /// expected to be absent.
    pub(crate) absent: Vec<Vec<u8>>,
    /// Paths the restore wrote,
    /// expected to hold the recorded stat data.
    pub(crate) present: Vec<RestoredPath>,
}

/// Write the restore record after the restore and its checks finished.
///
/// # Errors
/// An index cannot be read or parsed,
/// or the record cannot be written.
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

pub(crate) fn publish_restore_changes(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    clone_root: &Path,
    admin_path: &Path,
    hash_length: usize,
) -> Result<(), String> {
    let seed_path: PathBuf = clone_root.join(".git").join("index");
    let seed: Vec<u8> = match read_worktree_index(seed_path.as_path()) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(format!(
                "the copied index {} cannot be read for the restore record ({error})",
                seed_path.display()
            ));
        }
    };
    let private_path: PathBuf = admin_path.join(PENDING_INDEX_NAME);
    let private: Vec<u8> = match read_worktree_index(private_path.as_path()) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(format!(
                "the private index {} cannot be read for the restore record ({error})",
                private_path.display()
            ));
        }
    };
    let before = match crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats(seed.as_slice(), hash_length) {
        Some(entries) => entries,
        None => {
            return Err(String::from(
                "the copied index has a layout the restore record reader does not know",
            ));
        }
    };
    let after = match crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats(private.as_slice(), hash_length) {
        Some(entries) => entries,
        None => {
            return Err(String::from(
                "the private index has a layout the restore record reader does not know",
            ));
        }
    };
    let mut before_by_path: BTreeMap<Vec<u8>, (u32, StoredStat)> = BTreeMap::new();
    for entry in before {
        before_by_path.insert(entry.path, (entry.mode, entry.stored));
    }
    let mut after_paths: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut absent: Vec<Vec<u8>> = Vec::new();
    let mut present: Vec<RestoredPath> = Vec::new();
    for entry in after {
        after_paths.insert(entry.path.clone());
        let same: bool = match before_by_path.get(entry.path.as_slice()) {
            Some((mode, stored)) => *mode == entry.mode && *stored == entry.stored,
            None => false,
        };
        if !same {
            present.push(RestoredPath {
                path: entry.path,
                stored: entry.stored,
            });
        }
    }
    for path in before_by_path.keys() {
        if !after_paths.contains(path) {
            absent.push(path.clone());
        }
    }
    let mut lines: Vec<String> = Vec::new();
    for path in &absent {
        lines.push(format!("absent={}", bytes_as_hexadecimal(path.as_slice())));
    }
    for entry in &present {
        lines.push(format!(
            "present={} {} {} {} {} {} {} {} {}",
            bytes_as_hexadecimal(entry.path.as_slice()),
            entry.stored.ctime_seconds,
            entry.stored.ctime_nanos,
            entry.stored.mtime_seconds,
            entry.stored.mtime_nanos,
            entry.stored.ino,
            entry.stored.uid,
            entry.stored.gid,
            entry.stored.size
        ));
    }
    lines.sort();
    let mut text: String = format!("nonce={}\nformat={CHANGES_FORMAT}\n", nonce.as_str());
    for line in lines {
        text.push_str(line.as_str());
        text.push('\n');
    }
    let path: PathBuf = home.join(restore_changes_name(slot));
    if let Err(error) = replace_private_file(path.as_path(), text.as_bytes()) {
        return Err(format!(
            "the restore change record {} cannot be written ({error})",
            path.display()
        ));
    }
    return Ok(());
}

/// Parse one decimal field of a present line.
fn parse_u32_field(
    path: &Path,
    field_text: &str,
) -> Result<u32, String> {
    return match field_text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_error) => Err(format!(
            "the restore change record {} holds a field that is not a number: `{field_text}`",
            path.display()
        )),
    };
}

/// Read this add's restore record,
/// or nothing when none of this add stands.
///
/// # Errors
/// The record cannot be read or is damaged.
pub(crate) fn read_restore_changes(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Result<Option<RestoreChanges>, String> {
    let path: PathBuf = home.join(restore_changes_name(slot));
    let bytes: Vec<u8> = match read_regular_file(path.as_path(), CHANGES_RECORD_LIMIT) {
        Ok(found) => found,
        Err(ReadRefusal::Missing) => return Ok(None),
        Err(refusal) => {
            return Err(format!(
                "the restore change record {} cannot be read ({refusal:?})",
                path.display()
            ));
        }
    };
    let text: String = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_not_text) => {
            return Err(format!(
                "the restore change record {} is not text",
                path.display()
            ));
        }
    };
    let mut record_nonce: Option<String> = None;
    let mut format: Option<String> = None;
    let mut absent: Vec<Vec<u8>> = Vec::new();
    let mut present: Vec<RestoredPath> = Vec::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!(
                "the restore change record {} holds a line without `=`",
                path.display()
            ));
        };
        match key {
            "nonce" => record_nonce = Some(String::from(value)),
            "format" => format = Some(String::from(value)),
            "absent" => {
                let Some(path_bytes) = hexadecimal_as_bytes(value) else {
                    return Err(format!(
                        "the restore change record {} names a path that is not hexadecimal",
                        path.display()
                    ));
                };
                absent.push(path_bytes);
            }
            "present" => {
                let fields: Vec<&str> = value.split(' ').collect();
                if fields.len() != 9 {
                    return Err(format!(
                        "the restore change record {} holds a present line with {} fields instead of nine",
                        path.display(),
                        fields.len()
                    ));
                }
                let Some(path_bytes) = hexadecimal_as_bytes(fields[0]) else {
                    return Err(format!(
                        "the restore change record {} names a path that is not hexadecimal",
                        path.display()
                    ));
                };
                present.push(RestoredPath {
                    path: path_bytes,
                    stored: StoredStat {
                        ctime_seconds: parse_u32_field(path.as_path(), fields[1])?,
                        ctime_nanos: parse_u32_field(path.as_path(), fields[2])?,
                        mtime_seconds: parse_u32_field(path.as_path(), fields[3])?,
                        mtime_nanos: parse_u32_field(path.as_path(), fields[4])?,
                        ino: parse_u32_field(path.as_path(), fields[5])?,
                        uid: parse_u32_field(path.as_path(), fields[6])?,
                        gid: parse_u32_field(path.as_path(), fields[7])?,
                        size: parse_u32_field(path.as_path(), fields[8])?,
                    },
                });
            }
            _other => {
                return Err(format!(
                    "the restore change record {} names unknown field `{key}`",
                    path.display()
                ));
            }
        }
    }
    if record_nonce.as_deref() != Some(nonce.as_str()) {
        return Ok(None);
    }
    if format.as_deref() != Some(CHANGES_FORMAT) {
        return Err(format!(
            "the restore change record {} is not format {CHANGES_FORMAT}",
            path.display()
        ));
    }
    return Ok(Some(RestoreChanges {
        absent,
        present,
    }));
}
