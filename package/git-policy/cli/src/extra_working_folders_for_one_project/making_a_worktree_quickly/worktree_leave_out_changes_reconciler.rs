//! What:
//!  The reconciliation state and the folder operations that turn a kept list
//!  and the changes since its snapshot into this snapshot's left-out folders.
//! Why:
//!  The paths and identities a kept list holds are checked against the change records
//!  and the snapshot tree,
//!  and each pass over changed folders changes that state in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reconciler = new Reconciler(tree, tracked, prune);
//! reconciler.addLeftOut(path, checkout);
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::{
    ChangeKind,
    ChangedPath,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::{
    KeptLeftOut,
    KeptList,
    ObjectIdentity,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_slash;
use std::collections::{
    BTreeMap,
    HashSet,
};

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

    /// Give the object identities of many folders,
    /// in the order asked.
    /// Why:
    ///  a whole walk's list needs one pool request per left-out folder,
    ///  so a mounted tree asks them several at once.
    fn identities_of(
        &mut self,
        relatives: &[&[u8]],
    ) -> Vec<Result<ObjectIdentity, String>> {
        return relatives
            .iter()
            .map(|relative| return self.identity_of(relative))
            .collect();
    }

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
pub(crate) struct Reconciler<'a> {
    /// The snapshot's folders.
    pub(crate) tree: &'a mut dyn TreeOfTheSnapshot,
    /// The directories the current index tracks something in.
    pub(crate) tracked: &'a HashSet<Vec<u8>>,
    /// The leave-out rules.
    pub(crate) prune: Prune,
    /// The left-outs of the new list so far,
    /// each with the proof of its folder.
    pub(crate) left_out: BTreeMap<Vec<u8>, (LeftOutFolder, ObjectIdentity)>,
    /// What was read.
    pub(crate) work: LeaveOutWork,
}

/// The name of one listed child.
fn name_of(child: &ListedChild) -> Vec<u8> {
    return child.name.clone();
}

/// The parent folder of a relative path,
/// the root being the empty path.
pub(crate) fn parent_of(relative: &[u8]) -> Vec<u8> {
    return match relative.iter().rposition(is_slash) {
        Some(index) => relative[..index].to_vec(),
        None => Vec::new(),
    };
}

/// Join one folder path and one child name.
pub(crate) fn join_path(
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
pub(crate) fn is_below(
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
pub(crate) fn is_at_or_below(
    path: &[u8],
    ancestor: &[u8],
) -> bool {
    return path == ancestor || is_below(path, ancestor);
}

/// Whether the full walk never reads a path under the root's `.git` or trash parent.
pub(crate) fn the_walk_never_reads(relative: &[u8]) -> bool {
    let trash: &[u8] = TRASH_PARENT.as_bytes();
    return relative == b".git"
        || relative.starts_with(b".git/")
        || is_at_or_below(relative, trash);
}

/// Whether a change path is a well-formed relative path.
pub(crate) fn valid_relative(relative: &[u8]) -> bool {
    if relative.is_empty() || relative[0] == b'/' || relative.contains(&0) {
        return false;
    }
    for component in relative.split(is_slash) {
        if component.is_empty() || component == b"." || component == b".." {
            return false;
        }
    }
    return true;
}

impl Reconciler<'_> {
    /// Remove every left-out at or below `root`.
    pub(crate) fn drop_at_or_below(
        &mut self,
        root: &[u8],
    ) {
        let mut kept: BTreeMap<Vec<u8>, (LeftOutFolder, ObjectIdentity)> = BTreeMap::new();
        for (path, value) in std::mem::take(&mut self.left_out) {
            if !is_at_or_below(path.as_slice(), root) {
                kept.insert(path, value);
            }
        }
        self.left_out = kept;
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
    pub(crate) fn consider_folder(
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
    pub(crate) fn scan_folder_whole(
        &mut self,
        relative: &[u8],
    ) -> Result<(), String> {
        let children: Vec<ListedChild> = self.tree.children_of(relative)?;
        self.work.folders_listed += 1;
        self.work.entries_listed += children.len();
        let names: Vec<Vec<u8>> = children.iter().map(name_of).collect();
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

    /// List one changed kept folder and check only whether it became another checkout,
    /// or a folder its name rule leaves out.
    pub(crate) fn scan_changed_folder(
        &mut self,
        relative: &[u8],
    ) -> Result<(), String> {
        if !relative.is_empty()
            && !self.tracked.contains(relative)
            && self.prune.skips_path(relative)
        {
            self.drop_at_or_below(relative);
            return self.add_left_out(relative, false);
        }
        let children: Vec<ListedChild> = self.tree.children_of(relative)?;
        self.work.folders_listed += 1;
        self.work.entries_listed += children.len();
        let names: Vec<Vec<u8>> = children.iter().map(name_of).collect();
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
pub(crate) fn inside_left_out(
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

/// The kept list entries whose folders are still in the snapshot.
pub(crate) fn present_list_entries<'a>(
    list: &'a KeptList,
    tree: &mut dyn TreeOfTheSnapshot,
) -> Result<Vec<&'a KeptLeftOut>, String> {
    let mut present_entries: Vec<&KeptLeftOut> = Vec::new();
    for entry in &list.entries {
        if !valid_relative(entry.relative.as_slice()) {
            return Err(String::from("the kept list holds an invalid path"));
        }
        match tree.contains_folder(entry.relative.as_slice()) {
            Ok(true) => present_entries.push(entry),
            Ok(false) => continue,
            Err(reason) => return Err(reason),
        }
    }
    return Ok(present_entries);
}

/// Drop every left-out folder under a removed or renamed folder from the reconciliation,
/// and answer the folders whose subtrees were dropped.
pub(crate) fn drop_removed_subtrees(
    reconciler: &mut Reconciler<'_>,
    relevant: &[&ChangedPath],
) -> Result<Vec<Vec<u8>>, String> {
    let mut dropped_subtrees: Vec<Vec<u8>> = Vec::new();
    for change in relevant {
        match change.kind {
            ChangeKind::Removed => {
                if change.folder == Some(true) {
                    dropped_subtrees.push(change.relative.clone());
                }
            }
            ChangeKind::Renamed => {
                if change.folder == Some(true) {
                    let Some(old) = change.renamed_from.as_ref() else {
                        return Err(String::from("a rename names no old path"));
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
    return Ok(dropped_subtrees);
}
