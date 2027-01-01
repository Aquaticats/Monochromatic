//! What:
//!  Which checkout the ignored files of a worktree are compared with,
//!  and the allowed or refused answer of that comparison.
//! Why:
//!  The second look keeps the ordering of cheap reasons before this question,
//!  and this file holds the checkout choice,
//!  the remembered comparison and the date of the add
//!  so the look stays under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! ignoredFilesReason({ context, commonDir, landedOn, source, fileComparison }, worktree, admin, creation); // string | undefined
//! ```

use super::worktree_removal_the_checkout_a_landed_commit_is_compared_in::{
    Landed,
    compared_checkout,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_compare_entry_match::{
    LIVE_REGULAR_FILE_OPENER,
    OpensRegularFiles,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::{
    Creation,
    added_by_the_wrapper,
};
use crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::an_ignored_file_unchanged_since_a_second::AddMoment;
use crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_file_comparisons::{
    RememberedComparisons,
    fresh_comparisons,
};
use crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_file_memory::{
    ComparisonMemory,
};
use crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_files::{
    TheAddsSnapshot,
    ignored_entries_alone_here_through,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use std::cell::OnceCell;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The memory and opener a second look asks for regular-file comparisons.
/// Why:
///  A control passes its own memory and an opener that counts opens,
///  while the service uses its process memory and the live opener.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileComparisonControls = { memory: ComparisonMemory; opener: OpensRegularFiles };
/// ```
#[derive(Clone, Copy)]
pub(crate) struct FileComparisonControls<'a> {
    /// The memory comparisons are looked up in and stored in.
    pub(crate) memory: &'a ComparisonMemory,
    /// The opener that reads both files when no remembered answer holds.
    pub(crate) opener: &'a dyn OpensRegularFiles,
}

/// What:
///  What the ignored-file question needs from the look.
/// Why:
///  The second look hands these fields in without this file reaching back into the look type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheIgnoredFileCheck = { context: GitContext; commonDir: string; landedOn?: Landed; source?: string; fileComparison?: FileComparisonControls };
/// ```
pub(crate) struct TheIgnoredFileCheck<'a> {
    /// How to start real Git.
    pub(crate) context: &'a GitContext,
    /// The canonical common Git directory.
    pub(crate) common_dir: &'a Path,
    /// The branch the work landed on and the commit that landed.
    pub(crate) landed_on: Option<Landed<'a>>,
    /// The folder compared when no landing names a branch.
    pub(crate) source: Option<&'a Path>,
    /// A control's memory and opener,
    /// or nothing for the service's own.
    pub(crate) file_comparison: Option<FileComparisonControls<'a>>,
}

/// What:
///  Why the ignored files keep this worktree,
///  or nothing when they do not.
/// Why:
///  This is the one question that opens copied files,
///  asked after the reasons that need no file content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ignoredFilesReason(check, worktree, admin, creation); // string | undefined
/// ```
pub(crate) fn ignored_files_reason(
    check: &TheIgnoredFileCheck<'_>,
    worktree: &Path,
    admin: &Path,
    creation: &Creation,
) -> Option<String> {
    // What: `match` takes the two cases apart; `(Option<PathBuf>, String)` is a pair of the folder, or nothing when no
    //       checkout holds the work, and the words naming it.
    // Why:  a landing is compared with a checkout that holds its work, never with where a command happens to run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [source, named]: [string | undefined, string] = check.landedOn ? comparedCheckout(check.landedOn) : [check.source, check.source];
    // ```
    let (source, named): (Option<PathBuf>, String) = match check.landed_on {
        Some(landed) => {
            match compared_checkout(check.context, check.common_dir, landed, worktree) {
                // What: `Ok(found)` is the answer, whose two parts are handed on as the pair.
                // Why:  with no folder, only a file that would be lost keeps the worktree, so the files are still listed below.
                Ok(found) => (found.folder, found.named),
                Err(reason) => {
                    return Some(format!(
                        "the checkout to compare with cannot be found for the work that landed on {}, so nothing is removed: {reason}",
                        landed.branch
                    ));
                }
            }
        }
        None => match check.source {
            // What: `to_path_buf` copies the borrowed path into an owned one.
            // Why:  both arms of the outer `match` answer with the same owned pair.
            Some(recorded) => (Some(recorded.to_path_buf()), recorded.display().to_string()),
            None => {
                return Some(String::from(
                    "nothing records a checkout to compare its ignored files with, as in a repository without a worktree, so nothing proves they are not yours",
                ));
            }
        },
    };
    // What: a struct value holding what the question needs, with `OnceCell::new()` as its still empty answer.
    // Why:  nothing is asked until a file differs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = new SnapshotOfTheAdd(creation, worktree, admin);
    // ```
    let snapshot: SnapshotOfTheAdd<'_> = SnapshotOfTheAdd {
        creation,
        worktree,
        admin,
        asked: OnceCell::new(),
    };
    // What: the service's memory and live opener, or the two a control handed in.
    // Why:  every look reads the same comparisons in the service's process,
    //       and a control counts the opens through an opener of its own.
    let controls: FileComparisonControls<'_> = match check.file_comparison {
        Some(chosen) => chosen,
        None => FileComparisonControls {
            memory: ComparisonMemory::service(),
            opener: &LIVE_REGULAR_FILE_OPENER,
        },
    };
    // What: the comparison that answers from the remembered pairs while both identities hold.
    // Why:  a repeated look at an unchanged copied file opens neither file.
    let remembered: RememberedComparisons<'_> =
        RememberedComparisons::new(controls.memory, worktree, controls.opener);
    // What: `as_deref` lends the folder inside the optional value, and `&snapshot` lends the value above.
    // Why:  with no folder, every ignored file and link is listed as one the removal would lose.
    let mut alone = match ignored_entries_alone_here_through(
        check.context,
        worktree,
        admin,
        source.as_deref(),
        &snapshot,
        &remembered,
    ) {
        Ok(found) => found,
        Err(reason) => {
            return Some(format!(
                "nothing proves the ignored files there are not yours, so nothing is removed: {reason}"
            ));
        }
    };
    // What: a removal never trusts a remembered answer, so an empty answer that came from the memory is read afresh.
    // Why:  a file changed since the remembered look must keep the worktree even when its stamps look unchanged.
    if alone.is_empty() && remembered.used_remembered() {
        let fresh = fresh_comparisons(controls.opener);
        alone = match ignored_entries_alone_here_through(
            check.context,
            worktree,
            admin,
            source.as_deref(),
            &snapshot,
            &fresh,
        ) {
            Ok(found) => found,
            Err(reason) => {
                return Some(format!(
                    "nothing proves the ignored files there are not yours, so nothing is removed: {reason}"
                ));
            }
        };
    }
    if alone.is_empty() {
        return None;
    }
    // What: `if source.is_none()` asks whether there was a folder to compare with.
    // Why:  the sentence must not say that a folder lacks the files when no folder was read.
    if source.is_none() {
        return Some(format!(
            "it holds ignored files ({}) and {named} so nothing proves they are not yours",
            alone.list()
        ));
    }
    return Some(format!(
        "it holds ignored files that {named} does not hold with the same bytes ({}), and nothing proves they are not yours",
        alone.list()
    ));
}

/// What:
///  What one look needs to date the add of a worktree,
///  and the answer once asked.
///  `'a` says the two borrowed values live as long as the struct.
/// Why:
///  Several differing files of one worktree ask the pool once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SnapshotOfTheAdd { asked?: AddMoment | undefined; constructor(creation, admin) {} }
/// ```
struct SnapshotOfTheAdd<'a> {
    /// How the worktree was made.
    creation: &'a Creation,
    /// The worktree whose root tells an ordinary copy from a btrfs snapshot.
    worktree: &'a Path,
    /// The worktree's registration folder.
    admin: &'a Path,
    /// The answer,
    /// empty until the first question.
    asked: OnceCell<Option<AddMoment>>,
}

/// What:
///  The second an add's moment names.
/// Why:
///  `Option::map` takes a named function for the second of a present moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const secondOfTheAddMoment = (moment: AddMoment) => moment.second;
/// ```
fn second_of_the_add_moment(moment: AddMoment) -> i64 {
    return moment.second;
}

impl TheAddsSnapshot for SnapshotOfTheAdd<'_> {
    fn second(&self) -> Option<i64> {
        return self.moment().map(second_of_the_add_moment);
    }

    fn moment(&self) -> Option<AddMoment> {
        // What: `if let Some(..)` runs when an answer is already kept; `*` copies it out.
        // Why:  the pool or the add's record is read once.
        if let Some(kept) = self.asked.get() {
            return *kept;
        }
        let answered: Option<AddMoment> = the_moment_of(self.creation, self.worktree, self.admin);
        // What: `set` fills the cell, and `let _` drops the answer that says it was already full.
        // Why:  the next file reads the kept value.
        let _already_full = self.asked.set(answered);
        return answered;
    }
}

/// What:
///  The moment the add finished giving the worktree its bytes:
///  the origin snapshot's creation second for a ZFS clone,
///  or the modification time of the add's record beside an ordinary registration,
///  or nothing when that cannot be read.
/// Why:
///  A worktree without that moment keeps every ignored file that differs,
///  and the log says why a clone had none or why an ordinary add's record cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theMomentOf(creation, admin) // AddMoment | undefined
/// ```
fn the_moment_of(
    creation: &Creation,
    worktree: &Path,
    admin: &Path,
) -> Option<AddMoment> {
    // What: `match` takes the two kinds of creation apart; `#[cfg(..)]` compiles the clone's arm on Linux alone.
    // Why:  the clone dates its files by its snapshot, the ordinary add by the record it writes after its copy.
    return match creation {
        Creation::Ordinary => the_moment_of_an_ordinary_add(worktree, admin),
        #[cfg(target_os = "linux")]
        Creation::Clone(binding) => {
            match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_second_a_clones_origin_snapshot_was_taken::second_the_add_took_its_snapshot(binding, admin) {
                // `Some(..)` is "present".
                Ok(second) => Some(AddMoment::snapshot(second)),
                Err(reason) => {
                    log(format!(
                        "no ignored file of the worktree whose registration is {} can be shown unchanged since the add: {reason}",
                        admin.display()
                    )
                    .as_str());
                    None
                }
            }
        }
    };
}

/// What:
///  The modification time of the record the ordinary add writes after its ignored-file copy,
///  with the registration folder's birth time carried for the copy proof.
/// Why:
///  The record is written only once the copy has finished,
///  so a file whose change time is before it was put there by the add and not by a later person;
///  the registration folder was made before Git filled the worktree and before the wrapper copied the ignored files,
///  so a copied file was born not before it.
///  This is also the btrfs add route:
///  the wrapper makes an empty subvolume,
///  Git fills the worktree into it,
///  the wrapper copies the ignored files,
///  and only then is the record written.
///  A record that cannot be read dates nothing and keeps a differing file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = lstat(join(admin, ADDED_RECORD_NAME)); return AddMoment.ordinary(record.mtime, record.mtime_nsec, admin);
/// ```
fn the_moment_of_an_ordinary_add(
    worktree: &Path,
    admin: &Path,
) -> Option<AddMoment> {
    use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::ADDED_RECORD_NAME;
    use std::os::unix::fs::MetadataExt as _;
    if !added_by_the_wrapper(admin, worktree) {
        log(format!(
            "no ignored file of the worktree {} can be shown unchanged since the add: the record of the add in {} is missing or damaged",
            worktree.display(),
            admin.display()
        )
        .as_str());
        return None;
    }
    let record: PathBuf = admin.join(ADDED_RECORD_NAME);
    return match std::fs::symlink_metadata(record.as_path()) {
        Ok(metadata) => {
            let second: i64 = metadata.mtime();
            let nanosecond: u32 = u32::try_from(metadata.mtime_nsec()).unwrap_or(0);
            // What: `if in_a_btrfs_snapshot(..)` picks the snapshot rule when the worktree root is a snapshot subvolume.
            // Why:  that add swapped in its source's tree with birth times older than the registration folder,
            //       so it must not be judged by the ordinary copy's younger-birth rule.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return inABtrfsSnapshot(worktree) ? AddMoment.btrfsSnapshot(second, nanosecond) : AddMoment.ordinary(second, nanosecond, admin);
            // ```
            let started: Option<(i64, u32)> = crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::started_of_the_add(
                admin, worktree,
            );
            if in_a_btrfs_snapshot(worktree) {
                return Some(AddMoment::btrfs_snapshot(second, nanosecond).with_started(started));
            }
            return Some(AddMoment::ordinary(second, nanosecond, admin).with_started(started));
        }
        Err(error) => {
            log(format!(
                "no ignored file of the worktree whose registration is {} can be shown unchanged since the add: the record of the add in {} cannot be read ({error})",
                admin.display(),
                admin.display()
            )
            .as_str());
            None
        }
    };
}

/// What:
///  Whether `worktree` is the root of a btrfs subvolume that is a snapshot of another subvolume.
/// Why:
///  The btrfs snapshot rung swaps such a snapshot into the destination whole;
///  its root is inode 256 with a nonzero parent UUID,
///  while a fresh subvolume the wrapper made for Git to fill has no parent UUID.
///  A failed ioctl or another filesystem answers no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inABtrfsSnapshot = (worktree) => isSubvolumeRoot(worktree) && subvolumeInfo(worktree).parentUuid !== zero;
/// ```
#[cfg(target_os = "linux")]
fn in_a_btrfs_snapshot(worktree: &Path) -> bool {
    use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_info;
    use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::is_subvolume_root;
    if !is_subvolume_root(worktree).unwrap_or(false) {
        return false;
    }
    // `match` on the ioctl answers yes only for a snapshot whose parent UUID is not all zero.
    return match subvolume_info(worktree) {
        Ok(info) => info.parent_uuid != [0; 16],
        Err(_) => false,
    };
}

/// What:
///  Whether `worktree` is a btrfs snapshot on a system without that ioctl.
/// Why:
///  This build has no btrfs snapshot route,
///  so no worktree it made is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inABtrfsSnapshot = (_worktree) => false;
/// ```
#[cfg(not(target_os = "linux"))]
fn in_a_btrfs_snapshot(_worktree: &Path) -> bool {
    return false;
}
