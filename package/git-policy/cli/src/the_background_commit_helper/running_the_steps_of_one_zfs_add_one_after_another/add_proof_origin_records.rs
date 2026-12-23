//! What:
//!  The records of what one fill changed,
//!  stored beside the add's records.
//! Why:
//!  The rollback compares an interrupted clone with a fresh clone of the origin snapshot,
//!  and only paths the add's own records explain may differ.
//!  A record that is missing,
//!  damaged,
//!  belongs to another add or has an older format explains nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const leftOut = readLeftOutChanges(home, slot, nonce);
//! const restore = readRestoreChanges(home, slot, nonce);
//! ```

use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::{
    MANIFEST_FILE_NAME,
    TRASH_PARENT,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use std::path::{
    Path,
    PathBuf,
};

/// The suffix of the record of left-out paths.
pub(crate) const LEFT_OUT_CHANGES_SUFFIX: &str = ".left-out-changes";

/// The format word both change records carry.
pub(crate) const CHANGES_FORMAT: &str = "v2";

/// The most bytes either change record may take.
pub(crate) const CHANGES_RECORD_LIMIT: u64 = 64 * 1024 * 1024;

/// What a leave-out record says about the one trash this add made.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LeftOutChanges {
    /// The trash directory's random name,
    /// or nothing when the leave-out made none.
    pub(crate) trash_name: Option<String>,
    /// The SHA-256 of the manifest file inside that trash.
    pub(crate) manifest_hash: Option<String>,
}

/// The record name of one slot's left-out paths.
pub(crate) fn left_out_changes_name(slot: &str) -> String {
    return format!("{slot}{LEFT_OUT_CHANGES_SUFFIX}");
}

/// Write the left-out record after the leave-out finished its trash.
///
/// # Errors
/// The manifest file cannot be read or the record cannot be written.
pub(crate) fn publish_left_out_changes(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    clone_root: &Path,
    manifest: Option<&crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest>,
) -> Result<(), String> {
    let (trash_name, manifest_hash): (Option<String>, Option<String>) = match manifest {
        Some(found) => {
            let path: PathBuf = clone_root
                .join(TRASH_PARENT)
                .join(found.name.as_str())
                .join(MANIFEST_FILE_NAME);
            let bytes: Vec<u8> = match read_regular_file(path.as_path(), CHANGES_RECORD_LIMIT) {
                Ok(bytes) => bytes,
                Err(refusal) => {
                    return Err(format!(
                        "the trash manifest {} cannot be read after the leave-out ({refusal:?})",
                        path.display()
                    ));
                }
            };
            (
                Some(found.name.clone()),
                Some(hexadecimal_of_bytes(sha256(bytes.as_slice()).as_slice())),
            )
        }
        None => (None, None),
    };
    let text: String = format!(
        "nonce={}\nformat={CHANGES_FORMAT}\ntrash={}\nmanifest={}\n",
        nonce.as_str(),
        trash_name.as_deref().unwrap_or("-"),
        manifest_hash.as_deref().unwrap_or("-")
    );
    let path: PathBuf = home.join(left_out_changes_name(slot));
    if let Err(error) = replace_private_file(path.as_path(), text.as_bytes()) {
        return Err(format!(
            "the left-out change record {} cannot be written ({error})",
            path.display()
        ));
    }
    return Ok(());
}

/// Read this add's left-out record,
/// or nothing when none of this add stands.
///
/// # Errors
/// The record cannot be read or is damaged.
pub(crate) fn read_left_out_changes(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Result<Option<LeftOutChanges>, String> {
    let path: PathBuf = home.join(left_out_changes_name(slot));
    let bytes: Vec<u8> = match read_regular_file(path.as_path(), CHANGES_RECORD_LIMIT) {
        Ok(found) => found,
        Err(ReadRefusal::Missing) => return Ok(None),
        Err(refusal) => {
            return Err(format!(
                "the left-out change record {} cannot be read ({refusal:?})",
                path.display()
            ));
        }
    };
    let text: String = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_not_text) => {
            return Err(format!(
                "the left-out change record {} is not text",
                path.display()
            ));
        }
    };
    let mut record_nonce: Option<String> = None;
    let mut format: Option<String> = None;
    let mut trash: Option<String> = None;
    let mut manifest: Option<String> = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!(
                "the left-out change record {} holds a line without `=`",
                path.display()
            ));
        };
        match key {
            "nonce" => record_nonce = Some(String::from(value)),
            "format" => format = Some(String::from(value)),
            "trash" => trash = Some(String::from(value)),
            "manifest" => manifest = Some(String::from(value)),
            _other => {
                return Err(format!(
                    "the left-out change record {} names unknown field `{key}`",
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
            "the left-out change record {} is not format {CHANGES_FORMAT}",
            path.display()
        ));
    }
    let trash_value: String = match trash {
        Some(value) => value,
        None => {
            return Err(format!(
                "the left-out change record {} names no trash",
                path.display()
            ));
        }
    };
    let manifest_value: String = match manifest {
        Some(value) => value,
        None => {
            return Err(format!(
                "the left-out change record {} names no manifest",
                path.display()
            ));
        }
    };
    let (trash_name, manifest_hash): (Option<String>, Option<String>) =
        if trash_value == "-" && manifest_value == "-" {
            (None, None)
        } else if trash_value != "-" && manifest_value != "-" {
            (Some(trash_value), Some(manifest_value))
        } else {
            return Err(format!(
                "the left-out change record {} names only one of trash and manifest",
                path.display()
            ));
        };
    return Ok(Some(LeftOutChanges {
        trash_name,
        manifest_hash,
    }));
}
