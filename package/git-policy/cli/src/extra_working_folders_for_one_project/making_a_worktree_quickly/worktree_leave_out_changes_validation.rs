//! What:
//!  The checks on a kept list and the changes since its snapshot before anything is reconciled.
//! Why:
//!  Every answer other than a fully consistent change answers walk,
//!  so a wrong or stale list never causes the add to move a folder the full walk keeps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const relevant = checkListAndRelevantChanges(list, from, changes, trackedChanged);
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::{
    ChangeKind,
    ChangedPath,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_reconciler::{
    Reconciler,
    is_below,
    the_walk_never_reads,
    valid_relative,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::{
    LEAVE_OUT_RULES_VERSION,
    KeptLeftOut,
    KeptList,
    ObjectIdentity,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    SnapshotIdentity,
};

/// What:
///  Whether the walk reads one path of a changed entry.
/// Why:
///  A changed path the walk never reads is dropped,
///  and a rename keeps the entry when either name is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWalkReads = (path: Uint8Array) => !theWalkNeverReads(path);
/// ```
fn the_walk_reads(path: &Vec<u8>) -> bool {
    return !the_walk_never_reads(path.as_slice());
}

/// Check the list's version,
/// snapshot and sorted entries,
/// and answer the changed paths the walk would read.
pub(crate) fn check_list_and_relevant_changes<'a>(
    list: &KeptList,
    from: SnapshotIdentity,
    changes: &'a [ChangedPath],
    tracked_changed_since_the_list: bool,
) -> Result<Vec<&'a ChangedPath>, String> {
    if tracked_changed_since_the_list {
        return Err(String::from(
            "the index-tracked paths changed since the kept list was made",
        ));
    }
    if list.rules_version != LEAVE_OUT_RULES_VERSION {
        return Err(format!(
            "the kept list follows rules version {} where this wrapper applies {}",
            list.rules_version, LEAVE_OUT_RULES_VERSION
        ));
    }
    if list.snapshot != from {
        return Err(String::from(
            "the kept list belongs to a snapshot other than the one the changes start at",
        ));
    }
    for index in 1..list.entries.len() {
        if list.entries[index - 1].relative >= list.entries[index].relative {
            return Err(String::from(
                "the kept list's folders are not strictly sorted by path",
            ));
        }
        if is_below(
            list.entries[index].relative.as_slice(),
            list.entries[index - 1].relative.as_slice(),
        ) {
            return Err(String::from(
                "the kept list holds a folder below another folder it leaves out",
            ));
        }
    }
    let mut relevant: Vec<&ChangedPath> = Vec::new();
    for change in changes {
        if !valid_relative(change.relative.as_slice()) {
            return Err(String::from(
                "a changed path is not a relative repository path",
            ));
        }
        let renamed_from: Option<&Vec<u8>> = change.renamed_from.as_ref();
        if let Some(old) = renamed_from
            && !valid_relative(old.as_slice())
        {
            return Err(String::from(
                "a renamed path's old name is not a relative repository path",
            ));
        }
        if change.folder.is_none() {
            return Err(String::from(
                "the change source does not say whether a changed path is a folder",
            ));
        }
        if change.kind == ChangeKind::Renamed && renamed_from.is_none() {
            return Err(String::from("a rename names no old path"));
        }
        // What:     `new_path_is_read` and `old_path_is_read` say whether the walk reads each path the change names.
        // Why:      A rename out of `.git` or the trash still has a visible new path to walk;
        // only a change whose every named path the walk never reads is dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newRead = !walkNeverReads(change.relative);
        // const oldRead = renamedFrom !== undefined && !walkNeverReads(renamedFrom);
        // if (!newRead && !oldRead) continue;
        // ```
        let new_path_is_read: bool = !the_walk_never_reads(change.relative.as_slice());
        let old_path_is_read: bool = renamed_from.as_deref().is_some_and(the_walk_reads);
        if !new_path_is_read && !old_path_is_read {
            continue;
        }
        relevant.push(change);
    }
    if !relevant.is_empty() && relevant.len() as u64 >= list.folders_walked.max(1) {
        return Err(format!(
            "the changes name {} paths, which is not fewer than the {} folders the walk that made the list listed",
            relevant.len(),
            list.folders_walked
        ));
    }
    return Ok(relevant);
}

/// Check each changed record against the stored identity of the old left-out path,
/// drop and answer for a rescan every folder whose modified identity names another object.
pub(crate) fn apply_identity_checks(
    reconciler: &mut Reconciler<'_>,
    relevant: &[&ChangedPath],
    present_entries: &[&KeptLeftOut],
) -> Result<Vec<Vec<u8>>, String> {
    let mut rescan_new_folder: Vec<Vec<u8>> = Vec::new();
    for change in relevant {
        let old_path: Option<&[u8]> = match change.kind {
            ChangeKind::Removed | ChangeKind::Modified => Some(change.relative.as_slice()),
            ChangeKind::Renamed => change.renamed_from.as_ref().map(Vec::as_slice),
            ChangeKind::Created => None,
        };
        let Some(old) = old_path else {
            continue;
        };
        for entry in present_entries {
            if entry.relative.as_slice() != old {
                continue;
            }
            if change.kind == ChangeKind::Modified
                && change.folder == Some(true)
                && entry.identity.object != change.object
            {
                if reconciler.left_out.remove(old).is_some() {
                    rescan_new_folder.push(old.to_vec());
                }
                continue;
            }
            if entry.identity.object != change.object
                || entry.identity.generation != change.generation
            {
                return Err(format!(
                    "changed path {} names object {} generation {} where the kept list holds object {} generation {}",
                    crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text(old),
                    change.object,
                    change.generation,
                    entry.identity.object,
                    entry.identity.generation
                ));
            }
        }
    }
    for change in relevant {
        if change.kind == ChangeKind::Modified
            && change.folder == Some(true)
            && let Some(found) = reconciler.left_out.get_mut(change.relative.as_slice())
        {
            found.1 = ObjectIdentity {
                object: change.object,
                generation: change.generation,
                mode: change.mode,
            };
        }
    }
    return Ok(rescan_new_folder);
}
