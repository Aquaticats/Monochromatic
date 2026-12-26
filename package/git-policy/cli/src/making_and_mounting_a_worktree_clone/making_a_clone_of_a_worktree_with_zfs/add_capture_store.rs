//! What:
//!  Where the capture and the proof's phase marker live,
//!  how they are published
//!  so a kill leaves either the old record or the new one,
//!  and how an add that took the claim clears another add's records at its slot.
//! Why:
//!  The capture stands beside the binding in the wrapper's folder,
//!  keyed by the slot and owned by the add's nonce
//!  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
//!  "What 'the captured source' is").
//!  The marker is a small file an add flips once the proof has passed,
//!  so a resume does not prove a tree that has already been written.
//!  Every publication is a private staging name,
//!  one exclusive link that replaces nothing,
//!  and the staging name's removal,
//!  which is the store precedent this repository uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! publishCapture(home, slot, capture); // staging, link, unlink staging
//! const found = readCapture(home, slot); // null: absent
//! ```

use super::add_capture::Capture;
use super::add_capture_record::{
    count_from_prefix,
    encode_capture,
    parse_capture,
    read_prefix,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_record_bound::capture_bound;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::SWEPT_CUT_OFF_ADD_SUFFIX;
use std::ffi::OsStr;
use std::io::Read as _;
use std::os::unix::fs::{
    MetadataExt as _,
    OpenOptionsExt,
};
use std::path::{
    Path,
    PathBuf,
};

/// The suffix of the capture record.
pub const CAPTURE_SUFFIX: &str = ".capture";

/// The suffix of the private staging name one publication fills.
pub const CAPTURE_STAGING_SUFFIX: &str = ".capture.pending";

/// The suffix of the proof's phase marker.
pub const MARKER_SUFFIX: &str = ".capture.passed";

/// The suffix of the settle marker,
/// which step 11 writes and this step clears
/// when it names another add.
pub const SETTLE_SUFFIX: &str = ".settle";

/// The suffix of the one path that kept a tree.
pub(crate) const KEPT_PATH_SUFFIX: &str = ".kept-tree";

/// The suffix of the record that a tree proof ended with no answer from the root handler.
pub(crate) const UNANSWERED_PROOF_SUFFIX: &str = ".proof-unanswered";

/// The suffix of the record of left-out paths.
pub(crate) const LEFT_OUT_CHANGES_SUFFIX: &str = ".left-out-changes";

/// The suffix of the record of restore changes.
pub(crate) const RESTORE_CHANGES_SUFFIX: &str = ".restore-changes";

/// The suffix of the record of one recovery's second clone.
pub(crate) const COMPARE_CLONE_SUFFIX: &str = ".compare-clone";

/// The folder below the record folder that holds what is left for the service,
/// one folder for each add.
pub(crate) const LEFT_OVER_FOLDER: &str = "left-over-comparisons";

/// The suffix of the record of the written space a new copy was made with.
pub(crate) const CLONE_WRITTEN_SUFFIX: &str = ".clone-written";

/// The record name of one slot's new copy's written space.
pub(crate) fn clone_written_name(slot: &str) -> String {
    return format!("{slot}{CLONE_WRITTEN_SUFFIX}");
}

/// The kept-path record name for one slot.
pub(crate) fn kept_path_name(slot: &str) -> String {
    return format!("{slot}{KEPT_PATH_SUFFIX}");
}

/// The unanswered-proof record name for one slot.
pub(crate) fn unanswered_proof_name(slot: &str) -> String {
    return format!("{slot}{UNANSWERED_PROOF_SUFFIX}");
}

/// The left-out change record name for one slot.
pub(crate) fn left_out_changes_name(slot: &str) -> String {
    return format!("{slot}{LEFT_OUT_CHANGES_SUFFIX}");
}

/// The restore change record name for one slot.
pub(crate) fn restore_changes_name(slot: &str) -> String {
    return format!("{slot}{RESTORE_CHANGES_SUFFIX}");
}

/// The capture's file name for one slot.
pub fn capture_name(slot: &str) -> String {
    return format!("{slot}{CAPTURE_SUFFIX}");
}

/// The staging name one capture publication fills.
pub fn capture_staging_name(slot: &str) -> String {
    return format!("{slot}{CAPTURE_STAGING_SUFFIX}");
}

/// The marker's file name for one slot.
pub fn marker_name(slot: &str) -> String {
    return format!("{slot}{MARKER_SUFFIX}");
}

/// The settle marker's file name for one slot.
pub fn settle_name(slot: &str) -> String {
    return format!("{slot}{SETTLE_SUFFIX}");
}

/// The mode of every record this store writes.
const RECORD_MODE: u32 = 0o600;

/// What:
///  Publish one capture under its real name,
///  replacing nothing.
/// Why:
///  A capture belongs to one add's nonce and is written once per add,
///  so a second publication at the same name is a refusal and not a merge.
///
/// # Errors
/// The staging file cannot be made or written,
/// the link is refused,
/// or the staging name cannot be removed.
pub fn publish_capture(
    home: &std::fs::File,
    slot: &str,
    capture: &Capture,
) -> std::io::Result<()> {
    let bytes: Vec<u8> = encode_capture(capture);
    return publish_once(
        home,
        capture_staging_name(slot).as_str(),
        capture_name(slot).as_str(),
        bytes.as_slice(),
        true,
    );
}

/// What:
///  Read one slot's capture,
///  or nothing when no capture stands.
/// Why:
///  A resume needs the facts,
///  and a capture whose bytes do not fit the grammar is refused by name rather than half read.
///
/// # Errors
/// The file is unreadable,
/// too large for its own count,
/// or not the grammar's.
pub fn read_capture(
    home: &Path,
    slot: &str,
) -> Result<Option<Capture>, String> {
    let path: PathBuf = home.join(capture_name(slot));
    let Some(prefix) = read_prefix(home, capture_name(slot).as_str())? else {
        return Ok(None);
    };
    let count: usize = count_from_prefix(prefix.as_slice())?;
    let limit: u64 = capture_bound(count);
    let bytes: Vec<u8> = match read_regular_file(path.as_path(), limit) {
        Ok(bytes) => bytes,
        Err(refusal) => {
            return Err(format!(
                "the capture {} cannot be read ({refusal:?})",
                path.display()
            ));
        }
    };
    check_the_records_owner(path.as_path())?;
    let text: String = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_not_text) => {
            return Err(format!("the capture {} is not text", path.display()));
        }
    };
    return match parse_capture(text.as_str()) {
        Ok(capture) => Ok(Some(capture)),
        Err(refusal) => Err(format!(
            "the capture {} is refused: {refusal}. Ways forward: read it and delete it, then run the add again",
            path.display()
        )),
    };
}

/// What:
///  Publish the proof's phase marker for one nonce.
/// Why:
///  The marker says the clone's tree was proven before the first write,
///  and its nonce says whose proof it is.
///
/// # Errors
/// The staging file or the link was refused.
pub fn publish_marker(
    home: &std::fs::File,
    slot: &str,
    nonce: &RequestNonce,
) -> std::io::Result<()> {
    let bytes: Vec<u8> = marker_bytes(nonce);
    return publish_once(
        home,
        marker_staging_name(slot).as_str(),
        marker_name(slot).as_str(),
        bytes.as_slice(),
        false,
    );
}

/// The line a marker carries when the frozen proof did not pass,
/// because another mount namespace held the clone and the add could not put it away.
const UNMOUNT_HELD_WAIVER: &str = "waived=unmount-held\n";

/// The marker's whole content for a tree the frozen proof passed.
pub fn marker_bytes(nonce: &RequestNonce) -> Vec<u8> {
    return format!("nonce={}\n", nonce.as_str()).into_bytes();
}

/// The marker's whole content for a tree the add fills without the frozen proof,
/// because its clone could not be unmounted while another mount namespace held it.
pub(crate) fn waiver_marker_bytes(nonce: &RequestNonce) -> Vec<u8> {
    return format!("nonce={}\n{UNMOUNT_HELD_WAIVER}", nonce.as_str()).into_bytes();
}

/// Publish the marker of a fill whose frozen proof was waived for a held clone.
///
/// # Errors
/// The staging file or the link was refused,
/// or another marker already stands at the slot.
pub(crate) fn publish_waiver_marker(
    home: &std::fs::File,
    slot: &str,
    nonce: &RequestNonce,
) -> std::io::Result<()> {
    let bytes: Vec<u8> = waiver_marker_bytes(nonce);
    return publish_once(
        home,
        marker_staging_name(slot).as_str(),
        marker_name(slot).as_str(),
        bytes.as_slice(),
        false,
    );
}

/// The staging name one marker publication fills.
fn marker_staging_name(slot: &str) -> String {
    return format!("{slot}{MARKER_SUFFIX}.pending");
}

/// What:
///  Whether the marker at one slot names this add's nonce.
/// Why:
///  A resume reads the marker rather than the capture,
///  and another add's marker is no proof of this one's.
///
/// # Errors
/// The marker is unreadable or its content is not the one line.
pub fn marker_is_ours(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Result<bool, String> {
    let path: PathBuf = home.join(marker_name(slot));
    let limit: u64 = marker_bytes(nonce)
        .len()
        .max(waiver_marker_bytes(nonce).len()) as u64
        + 1;
    let bytes: Vec<u8> = match read_regular_file(path.as_path(), limit) {
        Ok(found) => found,
        Err(
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::Missing,
        ) => return Ok(false),
        Err(refusal) => {
            return Err(format!(
                "the proof marker {} cannot be read ({refusal:?})",
                path.display()
            ));
        }
    };
    if bytes != marker_bytes(nonce) && bytes != waiver_marker_bytes(nonce) {
        let found: String = String::from_utf8_lossy(bytes.as_slice()).trim().to_string();
        return Err(format!(
            "the proof marker {} says `{found}`, and this add's nonce is {}",
            path.display(),
            nonce.as_str()
        ));
    }
    return Ok(true);
}

/// What:
///  Remove one capture and its marker,
///  in the design's order:
///  the marker,
///  then the record,
///  and the settle marker last when this step wrote one.
/// Why:
///  A kill at any removal leaves a state the resume can read,
///  and a leftover marker whose capture is gone is refused by the reader rather than trusted.
pub fn remove_capture(
    home: &Path,
    slot: &str,
) {
    let _marker: std::io::Result<()> = std::fs::remove_file(home.join(marker_name(slot)));
    let _capture: std::io::Result<()> = std::fs::remove_file(home.join(capture_name(slot)));
    super::add_fill_tree_store::remove_the_fill_tree(home, slot);
    let _written: std::io::Result<()> = std::fs::remove_file(home.join(clone_written_name(slot)));
}

/// What:
///  Clear another add's capture,
///  marker,
///  settle marker and staging name at one slot,
///  and leave this add's own alone.
/// Why:
///  An add that has just taken the claim is the only owner of the slot,
///  so a record with another nonce was left by an add that is not running.
///  The next add clears it,
///  which is what makes "remove it and run the same add again" work after a pending worktree is removed.
///
/// # Errors
/// The folder cannot be listed,
/// or a record of another add cannot be removed.
pub fn clear_other_adds_records(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Result<(), String> {
    let names: [String; 13] = [
        capture_name(slot),
        marker_name(slot),
        settle_name(slot),
        capture_staging_name(slot),
        super::add_fill_tree_store::fill_tree_name(slot),
        kept_path_name(slot),
        unanswered_proof_name(slot),
        left_out_changes_name(slot),
        restore_changes_name(slot),
        clone_written_name(slot),
        super::unfinished_add_record_names::clean_removes_name(slot),
        super::unfinished_add_record_names::attempt_name(slot),
        format!("{slot}{SWEPT_CUT_OFF_ADD_SUFFIX}"),
    ];
    for name in names {
        let path: PathBuf = home.join(name.as_str());
        let prefix: Vec<u8> = match prefix_of(path.as_path(), 4096) {
            Ok(found) => found,
            Err(refusal) if refusal.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "another add's record {} cannot be read ({error})",
                    path.display()
                ));
            }
        };
        let mut ours: bool = false;
        let wanted: &[u8] = nonce.as_str().as_bytes();
        for window in prefix.windows(wanted.len()) {
            if window == wanted {
                ours = true;
                break;
            }
        }
        if ours {
            continue;
        }
        if let Err(error) = std::fs::remove_file(path.as_path()) {
            return Err(format!(
                "another add's record {} cannot be removed ({error})",
                path.display()
            ));
        }
    }
    return Ok(());
}

/// Publish `bytes` under `staging` and then under `name`,
/// replacing nothing.
fn publish_once(
    home: &std::fs::File,
    staging: &str,
    name: &str,
    bytes: &[u8],
    stop_half_written: bool,
) -> std::io::Result<()> {
    use std::io::Write as _;
    let staging_path: PathBuf = home_path(home, staging)?;
    let _stale: std::io::Result<()> = std::fs::remove_file(staging_path.as_path());
    let mut file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(RECORD_MODE)
        .open(staging_path.as_path())?;
    let stop_half: bool = stop_half_written
        && crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(
            crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_stop_after_variable::STOP_AFTER_VARIABLE,
        )
        .as_deref()
            == Some("capture-half-written");
    if stop_half {
        let half: usize = bytes.len() / 2;
        file.write_all(&bytes[..half])?;
        file.sync_all()?;
        // SAFETY: the call sends this process a signal and touches nothing else.
        unsafe { libc::raise(libc::SIGKILL) };
    }
    file.write_all(bytes)?;
    file.sync_all()?;
    crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_owned_removal::link_open_file_at(&file, home, OsStr::new(name))?;
    drop(file);
    std::fs::remove_file(staging_path.as_path())?;
    home.sync_all()?;
    return Ok(());
}

/// The path one name below the home has,
/// read back from the held folder.
fn home_path(
    home: &std::fs::File,
    name: &str,
) -> std::io::Result<PathBuf> {
    return Ok(crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path(home).join(name));
}

/// The first `most` bytes of one file,
/// however large the file is.
fn prefix_of(
    path: &Path,
    most: u64,
) -> std::io::Result<Vec<u8>> {
    let file: std::fs::File = std::fs::File::open(path)?;
    let mut bytes: Vec<u8> = Vec::new();
    file.take(most).read_to_end(&mut bytes)?;
    return Ok(bytes);
}

/// Refuse a record another account owns or one this account's group or others may write.
fn check_the_records_owner(path: &Path) -> Result<(), String> {
    let found: std::fs::Metadata = match std::fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the capture {} cannot be examined ({error})",
                path.display()
            ));
        }
    };
    // SAFETY: `geteuid` has no preconditions and reads this process's own identity.
    let ours: u32 = unsafe { libc::geteuid() };
    if found.uid() != ours {
        return Err(format!(
            "the capture {} belongs to account {}, and this is account {ours}; Ways forward: read it and delete it as its owner, then run the add again",
            path.display(),
            found.uid()
        ));
    }
    if found.mode() & 0o077 != 0 {
        return Err(format!(
            "the capture {} may be written by this account's group or others (mode {:o}); Ways forward: stop the account that could write it and delete the record, then run the add again",
            path.display(),
            found.mode() & 0o777
        ));
    }
    return Ok(());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_capture_store_tests.rs"]
mod tests;
