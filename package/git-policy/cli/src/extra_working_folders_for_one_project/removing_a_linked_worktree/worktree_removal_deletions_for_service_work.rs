//! What:
//!  The deletion-record fingerprint kept for one service work item,
//!  so a retry of that same work skips only the unchanged lines it already wrote.
//! Why:
//!  The evidence belongs to the work item rather than to a worktree's registration:
//!  an unrelated typed removal or a new hand-over logs its own intent even for the same names,
//!  and no write here changes the registration's change time that names a removal record.
//!  The first line names the item's creation time,
//!  so an item that reused an id for a later hand-over still reads no earlier evidence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! remember(commonDir, { id: item.id(), created: item.created }, fingerprint);
//! const known = recorded(commonDir, item);
//! forget(commonDir, item.id());
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use std::path::{
    Path,
    PathBuf,
};

/// The module tag for diagnostics.
const TAG: &str = "worktreeRemovalDeletions";

/// The folder under the common Git directory that holds one service work item's recorded deletion fingerprint.
const RECORDED_DELETIONS_FOLDER: &str = "monochromatic-git-policy-cli/removals-recorded-deletions";

/// What:
///  The path of one service work item's recorded deletion fingerprint.
/// Why:
///  The item id is the queue's idempotency key,
///  so two items of one repository never share this evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workItemEvidencePath = (commonDir, id) => join(commonDir, RECORDED_DELETIONS_FOLDER, id);
/// ```
fn recorded_deletions_path(
    common_dir: &Path,
    id: &str,
) -> PathBuf {
    return common_dir.join(RECORDED_DELETIONS_FOLDER).join(id);
}

/// What:
///  The recorded fingerprint of this service work item,
///  when the evidence names the same creation time.
/// Why:
///  A new hand-over for the same path and id has another creation time,
///  so it reads no evidence and logs its own intent;
///  only a retry of the same work item sees what it wrote before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordedForWorkItem = (commonDir, item) => readText(workItemEvidencePath(commonDir, item.id()))?.startsWith(item.created + '\n') ? fingerprint : undefined;
/// ```
pub(crate) fn recorded_deletions_for_work_item(
    common_dir: &Path,
    item: &WorkItem,
) -> Option<String> {
    let text: String =
        read_plain_text(recorded_deletions_path(common_dir, item.id().as_str()).as_path()).ok()?;
    let created_line: String = format!("{}\n", item.created);
    let fingerprint: &str = text.strip_prefix(created_line.as_str())?.trim_end();
    return (!fingerprint.is_empty()).then_some(fingerprint.to_owned());
}

/// What:
///  Write one service work item's evidence,
///  replacing an earlier one when asked,
///  and logging a failure without stopping the removal.
/// Why:
///  Failed evidence costs only a duplicate line on a later retry,
///  as the deletion record itself never blocks a removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeEvidence(commonDir, item, fingerprint, replace)
/// ```
fn write_recorded_deletions_for_work_item(
    common_dir: &Path,
    item: &WorkItem,
    fingerprint: &str,
    replace: bool,
) -> bool {
    let path: PathBuf = recorded_deletions_path(common_dir, item.id().as_str());
    if !replace && path.exists() {
        return false;
    }
    let Some(parent): Option<&Path> = path.parent() else {
        return false;
    };
    let mut failure: Option<String> = match create_private_directory_all(parent) {
        Ok(()) => None,
        Err(error) => Some(format!("cannot have its folder made: {error}")),
    };
    if failure.is_none() {
        let text: String = format!("{}\n{fingerprint}\n", item.created);
        let result: std::io::Result<()> = if replace {
            replace_private_file_unsynced(path.as_path(), text.as_bytes())
        } else {
            write_private_file_unsynced(path.as_path(), text.as_bytes())
        };
        match result {
            Ok(()) => return true,
            Err(error) if !replace && error.kind() == std::io::ErrorKind::AlreadyExists => {
                return false;
            }
            Err(error) => failure = Some(format!("cannot be written: {error}")),
        }
    }
    if let Some(why) = failure {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            TAG,
            format!(
                "the deletion record already written for a work removal cannot be remembered in {}: {why}",
                path.display()
            )
            .as_str(),
        );
    }
    return false;
}

/// What:
///  Replace one service work item's recorded deletion fingerprint.
/// Why:
///  The service retry compares its next reading against this fingerprint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeEvidence(commonDir, item, fingerprint, true);
/// ```
pub(crate) fn remember_recorded_deletions_for_work_item(
    common_dir: &Path,
    item: &WorkItem,
    fingerprint: &str,
) {
    let _written: bool =
        write_recorded_deletions_for_work_item(common_dir, item, fingerprint, true);
}

/// What:
///  Publish one new service work item's evidence before its queue record can be seen,
///  answering whether this call wrote it.
/// Why:
///  A service that starts at the wake reads the evidence for its item,
///  while evidence an earlier item of the same id wrote is left standing so that work keeps its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const published = writeEvidence(commonDir, item, fingerprint, false);
/// ```
pub(crate) fn remember_recorded_deletions_for_a_new_work_item(
    common_dir: &Path,
    item: &WorkItem,
    fingerprint: &str,
) -> bool {
    return write_recorded_deletions_for_work_item(common_dir, item, fingerprint, false);
}

/// What:
///  Drop one work item's recorded deletion fingerprint when its worktree is gone.
/// Why:
///  Evidence that outlived its removal would let a later item that reused an id skip its own lines,
///  so the folder goes with its last evidence file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unlink(workItemEvidencePath(commonDir, id)); try { rmdir(folder); } catch {}
/// ```
pub(crate) fn forget_recorded_deletions_for_work_item(
    common_dir: &Path,
    id: &str,
) {
    let path: PathBuf = recorded_deletions_path(common_dir, id);
    let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
    let _empty: std::io::Result<()> =
        std::fs::remove_dir(common_dir.join(RECORDED_DELETIONS_FOLDER).as_path());
}
