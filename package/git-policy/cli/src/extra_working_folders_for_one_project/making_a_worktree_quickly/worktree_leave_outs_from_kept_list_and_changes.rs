//! What:
//!  The folders a new worktree leaves out,
//!  worked out from a kept list of an earlier snapshot and what changed since,
//!  or the answer that the full walk must run instead.
//! Why:
//!  Every add lists 65,268 folders to find about 524 left-outs;
//!  the kept list already holds those 524,
//!  and only changed or new folders need listing,
//!  but any unclear or too-large change answers walk so a wrong list never moves work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = leaveOutsFromKeptListAndChanges({ list, from, to, changes, tracked, prune, tree });
//! // { kind: 'from-list', leftOut, list, work } | { kind: 'walk', reason }
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::{
    ChangeKind,
    ChangedPath,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_reconciler::{
    Reconciler,
    drop_removed_subtrees,
    inside_left_out,
    is_at_or_below,
    is_below,
    parent_of,
    present_list_entries,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_validation::{
    apply_identity_checks,
    check_list_and_relevant_changes,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::{
    LEAVE_OUT_RULES_VERSION,
    KeptLeftOut,
    KeptList,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    SnapshotIdentity,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use std::collections::{
    BTreeMap,
    HashSet,
};

/// Whether `path` is one of `ancestors` or lies below one.
fn any_at_or_below(
    path: &[u8],
    ancestors: &[Vec<u8>],
) -> bool {
    for ancestor in ancestors {
        if is_at_or_below(path, ancestor.as_slice()) {
            return true;
        }
    }
    return false;
}

/// Whether `path` lies strictly below one of `ancestors`.
fn any_below(
    path: &[u8],
    ancestors: &[Vec<u8>],
) -> bool {
    for ancestor in ancestors {
        if is_below(path, ancestor.as_slice()) {
            return true;
        }
    }
    return false;
}

/// Whether one of `directories` is `path`.
fn touched_by(
    path: &[u8],
    directories: &[Vec<u8>],
) -> bool {
    for directory in directories {
        if directory.as_slice() == path {
            return true;
        }
    }
    return false;
}

/// Orders two paths by length first,
/// then by bytes.
fn shorter_path_first(
    left: &Vec<u8>,
    right: &Vec<u8>,
) -> std::cmp::Ordering {
    let by_length: std::cmp::Ordering = left.len().cmp(&right.len());
    return match by_length {
        std::cmp::Ordering::Equal => left.cmp(right),
        other => other,
    };
}

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_reconciler::{
    LeaveOutAnswer,
    LeaveOutWork,
    LeftOutFolder,
    ListFromChanges,
    ListedChild,
    TreeOfTheSnapshot,
};

/// Work out the new list from the kept list and the changes,
/// or say walk.
/// Why:
///  Every answer other than a fully consistent change answers walk:
///  a wrong or stale list must never cause the add to move a folder the full walk keeps.
pub fn leave_outs_from_kept_list_and_changes(
    list: &KeptList,
    from: SnapshotIdentity,
    to: SnapshotIdentity,
    changes: &[ChangedPath],
    tracked_changed_since_the_list: bool,
    tracked: &HashSet<Vec<u8>>,
    prune: Prune,
    tree: &mut dyn TreeOfTheSnapshot,
) -> LeaveOutAnswer {
    let relevant: Vec<&ChangedPath> = match check_list_and_relevant_changes(
        list,
        from,
        changes,
        tracked_changed_since_the_list,
    ) {
        Ok(found) => found,
        Err(reason) => return LeaveOutAnswer::Walk(reason),
    };
    let present_entries: Vec<&KeptLeftOut> = match present_list_entries(list, tree) {
        Ok(found) => found,
        Err(reason) => return LeaveOutAnswer::Walk(reason),
    };
    let mut reconciler: Reconciler<'_> = Reconciler {
        tree,
        tracked,
        prune,
        left_out: BTreeMap::new(),
        work: LeaveOutWork::default(),
    };
    for entry in present_entries.iter().copied() {
        let kept: LeftOutFolder = LeftOutFolder {
            relative: entry.relative.clone(),
            checkout: entry.checkout,
        };
        reconciler
            .left_out
            .insert(entry.relative.clone(), (kept, entry.identity));
    }
    let rescan_new_folder: Vec<Vec<u8>> = match apply_identity_checks(
        &mut reconciler,
        relevant.as_slice(),
        present_entries.as_slice(),
    ) {
        Ok(found) => found,
        Err(reason) => return LeaveOutAnswer::Walk(reason),
    };
    let dropped_subtrees: Vec<Vec<u8>> =
        match drop_removed_subtrees(&mut reconciler, relevant.as_slice()) {
            Ok(found) => found,
            Err(reason) => return LeaveOutAnswer::Walk(reason),
        };
    let mut rescan_whole: Vec<Vec<u8>> = rescan_new_folder;
    for entry in &list.entries {
        if !reconciler.left_out.contains_key(&entry.relative) {
            continue;
        }
        if tracked.contains(entry.relative.as_slice()) {
            reconciler.left_out.remove(&entry.relative);
            rescan_whole.push(entry.relative.clone());
        }
    }
    let mut directories: Vec<Vec<u8>> = Vec::new();
    for change in &relevant {
        match change.kind {
            ChangeKind::Modified => {
                if change.folder == Some(true) {
                    directories.push(change.relative.clone());
                }
            }
            ChangeKind::Created => {
                directories.push(parent_of(change.relative.as_slice()));
            }
            ChangeKind::Removed => {
                directories.push(parent_of(change.relative.as_slice()));
            }
            ChangeKind::Renamed => {
                directories.push(parent_of(change.relative.as_slice()));
                if let Some(old) = change.renamed_from.as_ref() {
                    directories.push(parent_of(old.as_slice()));
                }
            }
        }
    }
    directories.sort();
    directories.dedup();
    let mut touched_old_left_outs: Vec<Vec<u8>> = Vec::new();
    for path in reconciler.left_out.keys() {
        if touched_by(path.as_slice(), directories.as_slice()) {
            touched_old_left_outs.push(path.clone());
        }
    }
    for path in touched_old_left_outs {
        let Some((entry, _identity)) = reconciler.left_out.get(path.as_slice()) else {
            continue;
        };
        if entry.checkout {
            reconciler.left_out.remove(path.as_slice());
            rescan_whole.push(path);
        }
    }
    let mut new_roots: Vec<Vec<u8>> = Vec::new();
    for change in &relevant {
        if change.folder != Some(true) {
            continue;
        }
        match change.kind {
            ChangeKind::Created => new_roots.push(change.relative.clone()),
            ChangeKind::Renamed => new_roots.push(change.relative.clone()),
            ChangeKind::Modified | ChangeKind::Removed => {}
        }
    }
    new_roots.sort_by(shorter_path_first);
    new_roots.dedup();
    for directory in &directories {
        if directory.as_slice() == b".git" || directory.as_slice() == TRASH_PARENT.as_bytes() {
            continue;
        }
        if any_at_or_below(directory.as_slice(), dropped_subtrees.as_slice()) {
            continue;
        }
        if inside_left_out(&reconciler.left_out, directory.as_slice()) {
            continue;
        }
        if directory.is_empty() {
            // A change directly at the root: only the checkout check at the root is never made by the walk,
            // and new folder roots below this call.
            continue;
        }
        if let Err(reason) = reconciler.scan_changed_folder(directory.as_slice()) {
            return LeaveOutAnswer::Walk(reason);
        }
    }
    let mut scanned_roots: Vec<Vec<u8>> = Vec::new();
    for root in new_roots {
        if root.as_slice() == b".git" || root.as_slice() == TRASH_PARENT.as_bytes() {
            continue;
        }
        if any_below(root.as_slice(), dropped_subtrees.as_slice()) {
            continue;
        }
        if inside_left_out(&reconciler.left_out, root.as_slice()) {
            continue;
        }
        if any_at_or_below(root.as_slice(), scanned_roots.as_slice()) {
            continue;
        }
        scanned_roots.push(root.clone());
        if let Err(reason) = reconciler.consider_folder(root.as_slice()) {
            return LeaveOutAnswer::Walk(reason);
        }
    }
    for path in rescan_whole {
        if any_at_or_below(path.as_slice(), dropped_subtrees.as_slice()) {
            continue;
        }
        if inside_left_out(&reconciler.left_out, path.as_slice()) {
            continue;
        }
        if let Err(reason) = reconciler.scan_folder_whole(path.as_slice()) {
            return LeaveOutAnswer::Walk(reason);
        }
    }
    let mut left_out: Vec<LeftOutFolder> = Vec::new();
    let mut previous: Option<Vec<u8>> = None;
    let mut kept_entries: Vec<KeptLeftOut> = Vec::new();
    for (path, (entry, identity)) in &reconciler.left_out {
        if let Some(before) = previous.as_deref()
            && is_below(path.as_slice(), before)
        {
            return LeaveOutAnswer::Walk(String::from(
                "the changed list would leave out a folder below another folder it leaves out",
            ));
        }
        if tracked.contains(path.as_slice()) {
            return LeaveOutAnswer::Walk(format!(
                "the changed list would leave out tracked path {}",
                crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text(path.as_slice())
            ));
        }
        previous = Some(path.clone());
        left_out.push(entry.clone());
        kept_entries.push(KeptLeftOut {
            relative: entry.relative.clone(),
            checkout: entry.checkout,
            identity: *identity,
        });
    }
    let mut dropped_count: u64 = 0;
    let mut created_count: u64 = 0;
    for change in &relevant {
        if change.folder != Some(true) {
            continue;
        }
        if change.kind == ChangeKind::Removed {
            dropped_count += 1;
        }
        if change.kind == ChangeKind::Created {
            created_count += 1;
        }
    }
    let folders_walked: u64 = list
        .folders_walked
        .saturating_sub(dropped_count)
        .saturating_add(created_count);
    let _from: SnapshotIdentity = from;
    return LeaveOutAnswer::FromList(ListFromChanges {
        left_out,
        list: KeptList {
            snapshot: to,
            rules_version: LEAVE_OUT_RULES_VERSION,
            folders_walked,
            walk_ms: list.walk_ms,
            walked_at_seconds: list.walked_at_seconds,
            tracked_dirs_digest: list.tracked_dirs_digest,
            entries: kept_entries,
        },
        work: reconciler.work,
    });
}

/// Controls of the change-following leave-out stay out of the release executable.
#[cfg(all(test, target_os = "linux"))]
#[path = "worktree_leave_outs_from_kept_list_and_changes_tests.rs"]
mod tests;
