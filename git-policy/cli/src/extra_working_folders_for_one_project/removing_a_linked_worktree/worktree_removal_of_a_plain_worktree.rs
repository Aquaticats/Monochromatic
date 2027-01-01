//! What:
//!  The removal of a clean plain worktree (one that is no subvolume),
//!  the record it writes before its first deletion,
//!  the next try that finishes what a kill cut short,
//!  and the report of a half-removed worktree of the older releases.
//! Why:
//!  Real Git deletes a plain worktree file by file,
//!  so a kill leaves a half-removed tree that Git's next unforced removal refuses as if the files were a
//!  person's own (`contains modified or untracked files, use --force to delete it`).
//!  The files it deleted were this program's removal's own.
//!  So the removal writes down,
//!  before its first deletion,
//!  that it judged this worktree clean at this HEAD and index,
//!  and which directory and registration it was proven against;
//!  and a next try that finds that record,
//!  only deletions standing against HEAD,
//!  and no entry newer than the removal began,
//!  goes on instead of refusing.
//!  A worktree whose only trouble is missing entries and which no such record names is an older
//!  release's half-removed worktree:
//!  it is named as that,
//!  the command that finishes it is printed,
//!  and nothing is finished there unasked,
//!  because a person can delete files on purpose.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await removeACleanPlainWorktree(request, held, registration);
//! const resumed = resumeARecordedPlainRemoval(request); // RemoveOutcome | undefined
//! finishRecordedPlainRemovals(commonDir); // registrations whose folder is gone
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::remove_tree_beneath;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_at,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_an_interrupted_destroy::owner_may_be_running;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_what_stood_when_it_was_allowed::{
    forget_what_stood,
    keep_what_stands,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_clears_the_registration::finish;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{
    RemoveRequest,
    TAG,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::{
    hex_of_path,
    path_of_hex,
};
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The folder of the common Git directory that holds one record per plain removal judged clean and begun.
pub(super) const PLAIN_REMOVALS_FOLDER: &str =
    "monochromatic-git-policy-cli/plain-worktree-removals";

/// The first line of every such record,
/// telling it from any other file this program keeps.
const MAGIC: &str = "plain-worktree-removal-clean=1";

/// The most bytes of one record that is read.
pub(super) const RECORD_LIMIT: u64 = 16384;

/// What:
///  The facts of one plain removal that was judged clean and whose first deletion may have begun.
/// Why:
///  A later try compares the worktree,
///  its registration and the commit against these before it goes on;
///  a replacement worktree at the same path is another object and is never finished by this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlainRecord = { owner?: string; id: string; admin: ObjectId; worktree: ObjectId; target: Path; head: String; index: String; destroyed: boolean };
/// ```
pub(super) struct PlainRecord {
    /// The command that wrote the record as `<pid>:<birth identity>`,
    /// absent for an earlier write.
    pub(super) owner: Option<String>,
    /// The registration's id below `worktrees`.
    pub(super) id: String,
    /// The identity of the registration when the worktree was proven clean.
    pub(super) admin: ObjectId,
    /// The identity of the worktree root when it was proven clean.
    pub(super) worktree: ObjectId,
    /// The path the removal named.
    pub(super) target: PathBuf,
    /// The bytes of the worktree's `HEAD` file,
    /// which names the commit or branch it stood on.
    pub(super) head: String,
    /// The encoded identity of the registration's index file,
    /// or `-` when it held none.
    pub(super) index: String,
    /// Whether the removal wrote down that the folder was removed.
    pub(super) destroyed: bool,
}

/// The path of the record of one target in the repository's common Git directory.
fn record_path(
    common_dir: &Path,
    target: &Path,
) -> PathBuf {
    let digest: String =
        hexadecimal_of_bytes(sha1(target.as_os_str().as_encoded_bytes()).as_slice());
    return common_dir.join(PLAIN_REMOVALS_FOLDER).join(digest);
}

/// What:
///  Write the record that this removal judged `target` clean at this HEAD and index,
///  before the first entry of it is deleted,
///  and the list of what stood there.
/// Why:
///  The record proves a later try that the missing entries are this program's own work,
///  and the list proves that nothing of a person's arrived after the removal began,
///  ignored files included,
///  which Git's own status never names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordCleanPlainRemoval(commonDir, registration, held, target, owner);
/// ```
fn record_clean(
    common_dir: &Path,
    registration: &Registration,
    held: &Held,
    target: &Path,
    owner: Option<&str>,
) -> Result<PlainRecord, String> {
    let head: String = match read_plain_file(&registration.admin.join("HEAD"), RECORD_LIMIT) {
        Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).trim().to_owned(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::from("-"),
        Err(error) => {
            return Err(format!(
                "the HEAD of {} cannot be read ({error})",
                target.display()
            ));
        }
    };
    let index: String = match identity_at(&held.admin, OsStr::new("index")) {
        Ok(found) => found.encode(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::from("-"),
        Err(error) => {
            return Err(format!(
                "the index of {} cannot be examined ({error})",
                target.display()
            ));
        }
    };
    let record: PlainRecord = PlainRecord {
        owner: owner.map(str::to_owned),
        id: registration.id.to_string_lossy().into_owned(),
        admin: held.admin_identity,
        worktree: held.identity,
        target: target.to_path_buf(),
        head,
        index,
        destroyed: false,
    };
    let folder: PathBuf = common_dir.join(PLAIN_REMOVALS_FOLDER);
    if let Err(error) = create_private_directory_all(folder.as_path()) {
        return Err(format!("{} cannot be made ({error})", folder.display()));
    }
    let path: PathBuf = record_path(common_dir, target);
    let bytes: Vec<u8> = encode(&record).into_bytes();
    if let Err(error) = replace_private_file_unsynced(path.as_path(), bytes.as_slice()) {
        return Err(format!("{} cannot be written ({error})", path.display()));
    }
    if let Err(reason) = keep_what_stands(path.as_path(), target) {
        return Err(format!(
            "what stands in {} cannot be listed ({reason})",
            target.display()
        ));
    }
    return Ok(record);
}

/// The bytes of one record,
/// one field to a line.
fn encode(record: &PlainRecord) -> String {
    let mut text: String = format!("{MAGIC}\n");
    if let Some(owner) = record.owner.as_ref() {
        text.push_str(format!("owner={owner}\n").as_str());
    }
    text.push_str(format!("id={}\n", record.id).as_str());
    text.push_str(format!("admin={}\n", record.admin.encode()).as_str());
    text.push_str(format!("worktree={}\n", record.worktree.encode()).as_str());
    text.push_str(format!("targetHex={}\n", hex_of_path(record.target.as_path())).as_str());
    text.push_str(format!("head={}\n", record.head).as_str());
    text.push_str(format!("index={}\n", record.index).as_str());
    if record.destroyed {
        text.push_str("destroyed=1\n");
    }
    return text;
}

/// Read one record,
/// or nothing when it is not one this build wrote.
pub(super) fn read_plain_removal(bytes: &[u8]) -> Option<PlainRecord> {
    let text: &str = std::str::from_utf8(bytes).ok()?;
    let mut lines = text.lines();
    if lines.next()? != MAGIC {
        return None;
    }
    let mut record: PlainRecord = PlainRecord {
        owner: None,
        id: String::new(),
        admin: ObjectId {
            device: 0,
            inode: 0,
            birth: None,
        },
        worktree: ObjectId {
            device: 0,
            inode: 0,
            birth: None,
        },
        target: PathBuf::new(),
        head: String::new(),
        index: String::new(),
        destroyed: false,
    };
    let mut seen_id: bool = false;
    let mut seen_admin: bool = false;
    let mut seen_worktree: bool = false;
    let mut seen_target: bool = false;
    for line in lines {
        if let Some(value) = line.strip_prefix("owner=") {
            record.owner = Some(value.to_owned());
        } else if let Some(value) = line.strip_prefix("id=") {
            record.id = value.to_owned();
            seen_id = true;
        } else if let Some(value) = line.strip_prefix("admin=") {
            record.admin = ObjectId::decode(value)?;
            seen_admin = true;
        } else if let Some(value) = line.strip_prefix("worktree=") {
            record.worktree = ObjectId::decode(value)?;
            seen_worktree = true;
        } else if let Some(value) = line.strip_prefix("targetHex=") {
            record.target = path_of_hex(value)?;
            seen_target = true;
        } else if let Some(value) = line.strip_prefix("head=") {
            record.head = value.to_owned();
        } else if let Some(value) = line.strip_prefix("index=") {
            record.index = value.to_owned();
        } else if line == "destroyed=1" {
            record.destroyed = true;
        }
    }
    return (seen_id && seen_admin && seen_worktree && seen_target).then_some(record);
}

/// The record of `target`,
/// when it is this worktree's own and its command is gone.
pub(super) fn record_of_removal(
    common_dir: &Path,
    target: &Path,
) -> Option<(PathBuf, PlainRecord)> {
    let path: PathBuf = record_path(common_dir, target);
    let bytes: Vec<u8> = read_plain_file(path.as_path(), RECORD_LIMIT).ok()?;
    let record: PlainRecord = read_plain_removal(bytes.as_slice())?;
    if record.target != target {
        return None;
    }
    if owner_may_be_running(record.owner.as_ref()) {
        return None;
    }
    return Some((path, record));
}

/// What:
///  Remove a clean plain worktree entry by entry,
///  write its record and its list before the first deletion,
///  and finish its registration.
/// Why:
///  A kill before the record leaves the whole worktree for the next command;
///  a kill after it leaves a record the next removal goes on with,
///  unless something newer than the removal arrived,
///  which keeps the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = removeACleanPlainWorktree(request, held, registration);
/// ```
pub(crate) fn remove_a_clean_plain_worktree(
    request: &RemoveRequest<'_>,
    held: &Held,
    registration: &Registration,
) -> RemoveOutcome {
    let target: &Path = request.plan.target.as_path();
    let owner: Option<String> = match current_birth_identity() {
        Ok(identity) => Some(format!("{}:{identity}", std::process::id())),
        Err(_) => None,
    };
    if let Err(reason) = record_clean(
        request.common_dir,
        registration,
        held,
        target,
        owner.as_deref(),
    ) {
        return RemoveOutcome::Refused(format!(
            "monochromatic-git-policy-cli: refusing to remove the worktree {}: nothing was removed, because the proof of this removal cannot be written: {reason}",
            target.display()
        ));
    }
    return delete_entries_finish_and_forget(
        request,
        held,
        registration,
        target,
        &record_path(request.common_dir, target),
    );
}

/// Delete the held worktree,
/// finish the registration and drop the record.
fn delete_entries_finish_and_forget(
    request: &RemoveRequest<'_>,
    held: &Held,
    registration: &Registration,
    target: &Path,
    record: &Path,
) -> RemoveOutcome {
    if let Err(reason) = remove_tree_beneath(
        held.parent_path.as_path(),
        &held.parent,
        held.name.as_os_str(),
        Some(held.identity),
    ) {
        debug(
            TAG,
            format!(
                "the plain removal of {} stopped before its folder went ({reason}); its record keeps the removal to finish",
                target.display()
            )
            .as_str(),
        );
        return RemoveOutcome::Incomplete(format!(
            "monochromatic-git-policy-cli: the removal of {} stopped before its folder went: {reason}. The next `git worktree remove` of this worktree goes on with it.",
            target.display()
        ));
    }
    mark_destroyed(record);
    let outcome: RemoveOutcome = finish(held, registration, request);
    if outcome == RemoveOutcome::Removed {
        forget_plain_record(request.common_dir, target);
        return RemoveOutcome::RemovedFileByFile;
    }
    return outcome;
}

/// Write `destroyed=1` into the record,
/// whole and replacing,
/// so a next command finishes a registration whose folder is gone.
pub(super) fn mark_destroyed(record: &Path) {
    let Ok(bytes) = read_plain_file(record, RECORD_LIMIT) else {
        return;
    };
    let Some(mut read) = read_plain_removal(bytes.as_slice()) else {
        return;
    };
    read.destroyed = true;
    let _written = replace_private_file_unsynced(record, encode(&read).into_bytes().as_slice());
}

/// Drop one record and its list of what stood.
pub(super) fn forget_plain_record(
    common_dir: &Path,
    target: &Path,
) {
    let path: PathBuf = record_path(common_dir, target);
    forget_what_stood(path.as_path());
    let _removed = std::fs::remove_file(path.as_path());
    let _kept = std::fs::remove_dir(common_dir.join(PLAIN_REMOVALS_FOLDER));
}

/// Controls of the plain worktree's recorded removal stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_of_a_plain_worktree_tests.rs"]
mod tests;
