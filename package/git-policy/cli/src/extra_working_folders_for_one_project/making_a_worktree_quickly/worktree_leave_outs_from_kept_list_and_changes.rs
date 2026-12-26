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
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    LEAVE_OUT_RULES_VERSION,
    KeptLeftOut,
    KeptList,
    ObjectIdentity,
    SnapshotIdentity,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use std::collections::{
    BTreeMap,
    HashSet,
};

/// One child a listing of a folder reported.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListedChild {
    /// Its name,
    /// one path component.
    pub name: Vec<u8>,
    /// Whether it is a folder;
    /// links and files are not followed.
    pub folder: bool,
    /// Whether it is the stand-in folder btrfs shows for a nested subvolume.
    pub stand_in: bool,
}

/// The folders and identities of the snapshot a new add reads.
/// Why:
///  The reconciliation reads only the folders its changes require and borrows no filesystem directly,
///  so controls supply the same view from a fixture tree.
pub trait TreeOfTheSnapshot {
    /// List one folder's entries,
    /// root named by an empty path.
    fn children_of(
        &mut self,
        relative: &[u8],
    ) -> Result<Vec<ListedChild>, String>;

    /// Give the object identity of one folder.
    fn identity_of(
        &mut self,
        relative: &[u8],
    ) -> Result<ObjectIdentity, String>;

    /// Whether a folder at this relative path is still in the snapshot.
    /// A folder the clone no longer has was left out before the list was read.
    fn contains_folder(
        &mut self,
        relative: &[u8],
    ) -> Result<bool, String>;
}

/// One folder the new worktree leaves out.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeftOutFolder {
    /// Its path below the checkout root,
    /// as exact bytes.
    pub relative: Vec<u8>,
    /// Whether it is another checkout.
    pub checkout: bool,
}

/// What the reconciliation read,
/// counted rather than timed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LeaveOutWork {
    /// Folder listings made.
    pub folders_listed: usize,
    /// Entry names those listings returned.
    pub entries_listed: usize,
    /// Folder identities asked for.
    pub identity_lookups: usize,
}

/// The new list the change path produced.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListFromChanges {
    /// The folders to leave out,
    /// sorted by path.
    pub left_out: Vec<LeftOutFolder>,
    /// The list to keep for the new snapshot.
    pub list: KeptList,
    /// What was read.
    pub work: LeaveOutWork,
}

/// What the add does next.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LeaveOutAnswer {
    /// The list followed the changes.
    FromList(ListFromChanges),
    /// The full walk must run,
    /// and this says why.
    Walk(String),
}

/// The working state of one reconciliation.
struct Reconciler<'a> {
    /// The snapshot's folders.
    tree: &'a mut dyn TreeOfTheSnapshot,
    /// The directories the current index tracks something in.
    tracked: &'a HashSet<Vec<u8>>,
    /// The leave-out rules.
    prune: Prune,
    /// The left-outs of the new list so far,
    /// each with the proof of its folder.
    left_out: BTreeMap<Vec<u8>, (LeftOutFolder, ObjectIdentity)>,
    /// What was read.
    work: LeaveOutWork,
}

/// The parent folder of a relative path,
/// the root being the empty path.
fn parent_of(relative: &[u8]) -> Vec<u8> {
    return match relative.iter().rposition(|byte| return *byte == b'/') {
        Some(index) => relative[..index].to_vec(),
        None => Vec::new(),
    };
}

/// Join one folder path and one child name.
fn join_path(
    parent: &[u8],
    name: &[u8],
) -> Vec<u8> {
    if parent.is_empty() {
        return name.to_vec();
    }
    let mut joined: Vec<u8> = Vec::with_capacity(parent.len() + 1 + name.len());
    joined.extend_from_slice(parent);
    joined.push(b'/');
    joined.extend_from_slice(name);
    return joined;
}

/// Whether `path` lies strictly below `ancestor`.
fn is_below(
    path: &[u8],
    ancestor: &[u8],
) -> bool {
    if ancestor.is_empty() {
        return !path.is_empty();
    }
    return path.len() > ancestor.len()
        && path.starts_with(ancestor)
        && path.get(ancestor.len()) == Some(&b'/');
}

/// Whether `path` is `ancestor` or lies below it.
fn is_at_or_below(
    path: &[u8],
    ancestor: &[u8],
) -> bool {
    return path == ancestor || is_below(path, ancestor);
}

/// Whether the full walk never reads a path under the root's `.git` or trash parent.
fn the_walk_never_reads(relative: &[u8]) -> bool {
    let trash: &[u8] = TRASH_PARENT.as_bytes();
    return relative == b".git"
        || relative.starts_with(b".git/")
        || is_at_or_below(relative, trash);
}

/// Whether a change path is a well-formed relative path.
fn valid_relative(relative: &[u8]) -> bool {
    if relative.is_empty() || relative[0] == b'/' || relative.contains(&0) {
        return false;
    }
    for component in relative.split(|byte| return *byte == b'/') {
        if component.is_empty() || component == b"." || component == b".." {
            return false;
        }
    }
    return true;
}

impl Reconciler<'_> {
    /// Remove every left-out at or below `root`.
    fn drop_at_or_below(
        &mut self,
        root: &[u8],
    ) {
        self.left_out
            .retain(|path, _value| return !is_at_or_below(path.as_slice(), root));
    }

    /// Add one folder the walk found to leave out.
    fn add_left_out(
        &mut self,
        relative: &[u8],
        checkout: bool,
    ) -> Result<(), String> {
        self.work.identity_lookups += 1;
        let identity: ObjectIdentity = self.tree.identity_of(relative)?;
        self.left_out.insert(
            relative.to_vec(),
            (
                LeftOutFolder {
                    relative: relative.to_vec(),
                    checkout,
                },
                identity,
            ),
        );
        return Ok(());
    }

    /// Consider one folder whose parent is kept:
    /// its path rule first,
    /// then its contents.
    fn consider_folder(
        &mut self,
        relative: &[u8],
    ) -> Result<(), String> {
        if relative == TRASH_PARENT.as_bytes() {
            return Ok(());
        }
        if !self.tracked.contains(relative) && self.prune.skips_path(relative) {
            return self.add_left_out(relative, false);
        }
        return self.scan_folder_whole(relative);
    }

    /// List one folder and walk every kept child folder whole.
    fn scan_folder_whole(
        &mut self,
        relative: &[u8],
    ) -> Result<(), String> {
        let children: Vec<ListedChild> = self.tree.children_of(relative)?;
        self.work.folders_listed += 1;
        self.work.entries_listed += children.len();
        let names: Vec<Vec<u8>> = children
            .iter()
            .map(|child| return child.name.clone())
            .collect();
        if !relative.is_empty()
            && !self.tracked.contains(relative)
            && self.prune.skips_checkout(names.as_slice())
        {
            return self.add_left_out(relative, true);
        }
        for child in &children {
            if !child.folder || child.stand_in {
                continue;
            }
            let child_path: Vec<u8> = join_path(relative, child.name.as_slice());
            if child_path == b".git" || child_path == TRASH_PARENT.as_bytes() {
                continue;
            }
            self.consider_folder(child_path.as_slice())?;
        }
        return Ok(());
    }

    /// List one changed kept folder and check only whether it became another checkout.
    fn scan_changed_folder(
        &mut self,
        relative: &[u8],
    ) -> Result<(), String> {
        let children: Vec<ListedChild> = self.tree.children_of(relative)?;
        self.work.folders_listed += 1;
        self.work.entries_listed += children.len();
        let names: Vec<Vec<u8>> = children
            .iter()
            .map(|child| return child.name.clone())
            .collect();
        if !relative.is_empty()
            && self.prune.skips_checkout(names.as_slice())
            && !self.tracked.contains(relative)
        {
            self.drop_at_or_below(relative);
            return self.add_left_out(relative, true);
        }
        return Ok(());
    }
}

/// Whether any current left-out folder contains `path` or is `path`.
fn inside_left_out(
    left_out: &BTreeMap<Vec<u8>, (LeftOutFolder, ObjectIdentity)>,
    path: &[u8],
) -> bool {
    for entry in left_out.keys() {
        if is_at_or_below(path, entry.as_slice()) {
            return true;
        }
    }
    return false;
}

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
    if tracked_changed_since_the_list {
        return LeaveOutAnswer::Walk(String::from(
            "the index-tracked paths changed since the kept list was made",
        ));
    }
    if list.rules_version != LEAVE_OUT_RULES_VERSION {
        return LeaveOutAnswer::Walk(format!(
            "the kept list follows rules version {} where this wrapper applies {}",
            list.rules_version, LEAVE_OUT_RULES_VERSION
        ));
    }
    if list.snapshot != from {
        return LeaveOutAnswer::Walk(String::from(
            "the kept list belongs to a snapshot other than the one the changes start at",
        ));
    }
    for index in 1..list.entries.len() {
        if list.entries[index - 1].relative >= list.entries[index].relative {
            return LeaveOutAnswer::Walk(String::from(
                "the kept list's folders are not strictly sorted by path",
            ));
        }
        if is_below(
            list.entries[index].relative.as_slice(),
            list.entries[index - 1].relative.as_slice(),
        ) {
            return LeaveOutAnswer::Walk(String::from(
                "the kept list holds a folder below another folder it leaves out",
            ));
        }
    }
    let mut relevant: Vec<&ChangedPath> = Vec::new();
    for change in changes {
        if !valid_relative(change.relative.as_slice()) {
            return LeaveOutAnswer::Walk(String::from(
                "a changed path is not a relative repository path",
            ));
        }
        let renamed_from: Option<&Vec<u8>> = change.renamed_from.as_ref();
        if let Some(old) = renamed_from
            && !valid_relative(old.as_slice())
        {
            return LeaveOutAnswer::Walk(String::from(
                "a renamed path's old name is not a relative repository path",
            ));
        }
        if change.folder.is_none() {
            return LeaveOutAnswer::Walk(String::from(
                "the change source does not say whether a changed path is a folder",
            ));
        }
        if change.kind == ChangeKind::Renamed && renamed_from.is_none() {
            return LeaveOutAnswer::Walk(String::from("a rename names no old path"));
        }
        if the_walk_never_reads(change.relative.as_slice()) && change.kind != ChangeKind::Renamed {
            continue;
        }
        if let Some(old) = renamed_from
            && the_walk_never_reads(old.as_slice())
        {
            continue;
        }
        relevant.push(change);
    }
    if !relevant.is_empty() && relevant.len() as u64 >= list.folders_walked.max(1) {
        return LeaveOutAnswer::Walk(format!(
            "the changes name {} paths, which is not fewer than the {} folders the walk that made the list listed",
            relevant.len(),
            list.folders_walked
        ));
    }
    let mut reconciler: Reconciler<'_> = Reconciler {
        tree,
        tracked,
        prune,
        left_out: BTreeMap::new(),
        work: LeaveOutWork::default(),
    };
    let mut present_entries: Vec<&KeptLeftOut> = Vec::new();
    for entry in &list.entries {
        if !valid_relative(entry.relative.as_slice()) {
            return LeaveOutAnswer::Walk(String::from("the kept list holds an invalid path"));
        }
        match tree.contains_folder(entry.relative.as_slice()) {
            Ok(true) => present_entries.push(entry),
            Ok(false) => continue,
            Err(reason) => return LeaveOutAnswer::Walk(reason),
        }
    }
    for entry in present_entries.iter().copied() {
        let kept: LeftOutFolder = LeftOutFolder {
            relative: entry.relative.clone(),
            checkout: entry.checkout,
        };
        reconciler
            .left_out
            .insert(entry.relative.clone(), (kept, entry.identity));
    }
    let mut rescan_new_folder: Vec<Vec<u8>> = Vec::new();
    // Validate each changed record that names an old left-out path against its stored identity.
    for change in &relevant {
        let old_path: Option<&[u8]> = match change.kind {
            ChangeKind::Removed | ChangeKind::Modified => Some(change.relative.as_slice()),
            ChangeKind::Renamed => change.renamed_from.as_ref().map(Vec::as_slice),
            ChangeKind::Created => None,
        };
        let Some(old) = old_path else {
            continue;
        };
        for entry in &present_entries {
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
                return LeaveOutAnswer::Walk(format!(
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
    for change in &relevant {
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
    let mut dropped_subtrees: Vec<Vec<u8>> = Vec::new();
    for change in &relevant {
        match change.kind {
            ChangeKind::Removed => {
                if change.folder == Some(true) {
                    dropped_subtrees.push(change.relative.clone());
                }
            }
            ChangeKind::Renamed => {
                if change.folder == Some(true) {
                    let Some(old) = change.renamed_from.as_ref() else {
                        return LeaveOutAnswer::Walk(String::from("a rename names no old path"));
                    };
                    dropped_subtrees.push(old.clone());
                }
            }
            ChangeKind::Created | ChangeKind::Modified => {}
        }
    }
    for dropped in &dropped_subtrees {
        reconciler.drop_at_or_below(dropped.as_slice());
    }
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
    let touched_old_left_outs: Vec<Vec<u8>> = reconciler
        .left_out
        .keys()
        .filter(|path| {
            return directories
                .iter()
                .any(|dir| return dir.as_slice() == path.as_slice());
        })
        .cloned()
        .collect();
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
    new_roots.sort_by(|left, right| {
        return left
            .len()
            .cmp(&right.len())
            .then_with(|| return left.cmp(right));
    });
    new_roots.dedup();
    for directory in &directories {
        if directory.as_slice() == b".git" || directory.as_slice() == TRASH_PARENT.as_bytes() {
            continue;
        }
        if dropped_subtrees
            .iter()
            .any(|root| return is_at_or_below(directory.as_slice(), root.as_slice()))
        {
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
        if dropped_subtrees
            .iter()
            .any(|dropped| return is_below(root.as_slice(), dropped.as_slice()))
        {
            continue;
        }
        if inside_left_out(&reconciler.left_out, root.as_slice()) {
            continue;
        }
        if scanned_roots
            .iter()
            .any(|scanned| return is_at_or_below(root.as_slice(), scanned.as_slice()))
        {
            continue;
        }
        scanned_roots.push(root.clone());
        if let Err(reason) = reconciler.consider_folder(root.as_slice()) {
            return LeaveOutAnswer::Walk(reason);
        }
    }
    for path in rescan_whole {
        if dropped_subtrees
            .iter()
            .any(|dropped| return is_at_or_below(path.as_slice(), dropped.as_slice()))
        {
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
