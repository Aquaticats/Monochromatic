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

use super::add_proof_tree_entry::entry_facts_beneath;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_own_manifest;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::{
    MANIFEST_FILE_NAME,
    TRASH_PARENT,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
    bytes_as_hexadecimal,
    hexadecimal_as_bytes,
};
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

/// What:
///  What the leave-out record says about one of the two folders the add makes above its trash,
///  `.claude` and `.claude/cli-git-trash`.
/// Why:
///  The fresh-copy comparison lets such a folder pass when the fresh copy lacks it,
///  and a file,
///  a link or a folder the leave-out did not make there is a person's and must keep the tree.
///  An older record did not write these fields and only lets a folder pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedTrashFolder = { kind: 'unknown' } | { kind: 'absent' } | { kind: 'present'; facts: Buffer };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum RecordedTrashFolder {
    /// An older record did not record the folder;
    /// only a folder may pass.
    Unknown,
    /// The leave-out found nothing at the path.
    Absent,
    /// The leave-out left the folder with these encoded comparison facts.
    Present(Vec<u8>),
}

/// What a leave-out record says about the one trash this add made.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LeftOutChanges {
    /// The trash directory's random name,
    /// or nothing when the leave-out made none.
    pub(crate) trash_name: Option<String>,
    /// The SHA-256 of the manifest file inside that trash.
    pub(crate) manifest_hash: Option<String>,
    /// The `.claude` folder as the leave-out left it.
    pub(crate) claude: RecordedTrashFolder,
    /// The `.claude/cli-git-trash` folder as the leave-out left it.
    pub(crate) trash_parent: RecordedTrashFolder,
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
    let claude: RecordedTrashFolder = recorded_trash_folder(clone_root, Path::new(".claude"))?;
    let trash_parent: RecordedTrashFolder =
        recorded_trash_folder(clone_root, Path::new(TRASH_PARENT))?;
    let text: String = format!(
        "nonce={}\nformat={CHANGES_FORMAT}\ntrash={}\nmanifest={}\nclaude={}\ntrash-parent={}\n",
        nonce.as_str(),
        trash_name.as_deref().unwrap_or("-"),
        manifest_hash.as_deref().unwrap_or("-"),
        recorded_folder_text(&claude),
        recorded_folder_text(&trash_parent)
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
    let mut claude: Option<RecordedTrashFolder> = None;
    let mut trash_parent: Option<RecordedTrashFolder> = None;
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
            "claude" => claude = Some(parse_recorded_folder(path.as_path(), value)?),
            "trash-parent" => {
                trash_parent = Some(parse_recorded_folder(path.as_path(), value)?);
            }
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
        claude: claude.unwrap_or(RecordedTrashFolder::Unknown),
        trash_parent: trash_parent.unwrap_or(RecordedTrashFolder::Unknown),
    }));
}

/// The comparison facts of one trash folder as the leave-out left it.
fn recorded_trash_folder(
    clone_root: &Path,
    relative: &Path,
) -> Result<RecordedTrashFolder, String> {
    return match entry_facts_beneath(clone_root, relative) {
        Ok(Some(facts)) => Ok(RecordedTrashFolder::Present(facts)),
        Ok(None) => Ok(RecordedTrashFolder::Absent),
        Err(error) => Err(format!(
            "the trash folder {} cannot be examined ({error})",
            relative.display()
        )),
    };
}

/// The record text of one trash folder:
/// its hex facts,
/// or `-` when it was absent.
fn recorded_folder_text(folder: &RecordedTrashFolder) -> String {
    return match folder {
        RecordedTrashFolder::Present(facts) => bytes_as_hexadecimal(facts.as_slice()),
        RecordedTrashFolder::Unknown | RecordedTrashFolder::Absent => String::from("-"),
    };
}

/// Read one trash folder's field of the record.
fn parse_recorded_folder(
    path: &Path,
    value: &str,
) -> Result<RecordedTrashFolder, String> {
    if value == "-" {
        return Ok(RecordedTrashFolder::Absent);
    }
    let Some(facts) = hexadecimal_as_bytes(value) else {
        return Err(format!(
            "the left-out change record {} names a trash folder that is not hexadecimal",
            path.display()
        ));
    };
    return Ok(RecordedTrashFolder::Present(facts));
}

/// Read the manifest file of one trash and check the record's hash.
pub(super) fn trash_manifest(
    clone_root: &Path,
    record: &LeftOutChanges,
) -> Result<Option<crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest>, String>{
    let Some(name) = record.trash_name.as_deref() else {
        return Ok(None);
    };
    let Some(wanted_hash) = record.manifest_hash.as_deref() else {
        return Err(String::from("the left-out record carries no manifest hash"));
    };
    let path: PathBuf = clone_root
        .join(TRASH_PARENT)
        .join(name)
        .join(MANIFEST_FILE_NAME);
    let metadata = match std::fs::symlink_metadata(path.as_path()) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the trash manifest {} cannot be examined ({error})",
                path.display()
            ));
        }
    };
    if !metadata.is_file() {
        return Err(format!(
            "the trash manifest {} is not one regular file",
            path.display()
        ));
    }
    let bytes: Vec<u8> = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(path.as_path(), crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the trash manifest {} cannot be read ({error})",
                path.display()
            ));
        }
    };
    let got: String = hexadecimal_of_bytes(sha256(bytes.as_slice()).as_slice());
    if got != wanted_hash {
        return Err(format!(
            "the trash manifest {} changed since the leave-out recorded it",
            path.display()
        ));
    }
    let manifest = match worktree_trash_own_manifest::read(clone_root, name) {
        Some(found) => found,
        None => {
            return Err(format!(
                "the trash manifest {} is not this trash's own",
                path.display()
            ));
        }
    };
    return Ok(Some(manifest));
}
