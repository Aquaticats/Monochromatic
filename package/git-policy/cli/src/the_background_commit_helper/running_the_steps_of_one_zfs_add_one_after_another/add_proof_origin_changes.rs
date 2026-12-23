//! What:
//!  The comparison of a mounted clone with a fresh clone of the same origin snapshot.
//! Why:
//!  A person's work may be written at any moment after the mount,
//!  so a rollback accepts only differences the add's own records explain.
//!  The walk follows no link and never runs Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const differs = compareCloneWithFreshCopy(cloneRoot, freshRoot, home, slot, nonce);
//! ```

use super::add_proof_kept_path::KeptPathFact;
use super::add_proof_origin_records::{
    LeftOutChanges,
    read_left_out_changes,
    trash_manifest,
};
use super::add_proof_origin_trash_folder::accept_the_adds_trash_folder;
use super::add_proof_origin_restore_records::{
    RestoreChanges,
    read_restore_changes,
};
use super::add_proof_origin_tree_walk::{
    TreeEntry,
    entries_of,
    has_stage_component,
    root_entry,
    same_object,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::{
    MANIFEST_FILE_NAME,
    TRASH_PARENT,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::stat_fields;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Compare a mounted clone with a fresh clone of the same origin snapshot,
///  accepting only the differences the add's records explain.
/// Why:
///  Any other difference belongs to a person and the tree is kept.
///
/// # Errors
/// A record or a tree cannot be read,
/// or an unexplained difference exists.
#[cfg(test)]
pub(crate) fn compare_a_clone_with_a_fresh_copy(
    clone_root: &Path,
    fresh_root: &Path,
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Result<(), String> {
    let mut kept: Option<KeptPathFact> = None;
    return compare_and_keep_path(clone_root, fresh_root, home, slot, nonce, &mut kept);
}

/// What:
///  The walked entries and records one fresh-copy comparison judges.
/// Why:
///  The walk is kept apart from the comparison so a control can hand the comparison folder facts it changes by hand where the account may change no owner or group on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WalkedTrees {
///   cloneRoot: string;
///   fresh: Map<Buffer, TreeEntry>;
///   current: Map<Buffer, TreeEntry>;
///   freshRootEntry: TreeEntry;
///   currentRootEntry: TreeEntry;
///   leftOut: LeftOutChanges | undefined;
///   restore: RestoreChanges | undefined;
/// }
/// ```
pub(super) struct WalkedTrees<'a> {
    /// The clone root the refusal names.
    pub(super) clone_root: &'a Path,
    /// The entries of the fresh copy.
    pub(super) fresh: &'a BTreeMap<Vec<u8>, TreeEntry>,
    /// The entries of the clone being compared.
    pub(super) current: &'a BTreeMap<Vec<u8>, TreeEntry>,
    /// The fresh copy's root folder entry.
    pub(super) fresh_root_entry: &'a TreeEntry,
    /// The clone's root folder entry.
    pub(super) current_root_entry: &'a TreeEntry,
    /// The leave-out record when one stands.
    pub(super) left_out: Option<&'a LeftOutChanges>,
    /// The restore record when one stands.
    pub(super) restore: Option<&'a RestoreChanges>,
}

/// Compare the two trees and answer the path that kept the tree when one path did.
pub(super) fn compare_and_keep_path(
    clone_root: &Path,
    fresh_root: &Path,
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    kept: &mut Option<KeptPathFact>,
) -> Result<(), String> {
    let left_out: Option<LeftOutChanges> = read_left_out_changes(home, slot, nonce)?;
    let restore: Option<RestoreChanges> = read_restore_changes(home, slot, nonce)?;
    let fresh: BTreeMap<Vec<u8>, TreeEntry> = entries_of(fresh_root)?;
    let current: BTreeMap<Vec<u8>, TreeEntry> = entries_of(clone_root)?;
    let fresh_root_entry: TreeEntry = root_entry(fresh_root)?;
    let current_root_entry: TreeEntry = root_entry(clone_root)?;
    let trees = WalkedTrees {
        clone_root,
        fresh: &fresh,
        current: &current,
        fresh_root_entry: &fresh_root_entry,
        current_root_entry: &current_root_entry,
        left_out: left_out.as_ref(),
        restore: restore.as_ref(),
    };
    return compare_walked_trees(trees, kept);
}

/// What:
///  Compare two walked trees against the add's records and name the path that kept the tree when one does.
/// Why:
///  A control can call this seam with folder facts it makes by hand,
///  so an owner or group change is still shown to keep the tree on a machine that lets the account change neither on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = compareWalkedTrees({ cloneRoot, fresh, current, freshRootEntry, currentRootEntry, leftOut, restore });
/// ```
pub(super) fn compare_walked_trees(
    trees: WalkedTrees<'_>,
    kept: &mut Option<KeptPathFact>,
) -> Result<(), String> {
    let WalkedTrees {
        clone_root,
        fresh,
        current,
        fresh_root_entry,
        current_root_entry,
        left_out,
        restore,
    } = trees;
    if fresh_root_entry.facts != current_root_entry.facts {
        *kept = Some(KeptPathFact {
            path: b".".to_vec(),
            facts: Some(current_root_entry.facts.clone()),
        });
        return Err(format!(
            "the root folder {} differs from the fresh copy",
            clone_root.display()
        ));
    }
    let mut fresh_handled: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut current_handled: BTreeSet<Vec<u8>> = BTreeSet::new();
    if let Some(record) = left_out {
        let claude_bytes: Vec<u8> = b".claude".to_vec();
        accept_the_adds_trash_folder(
            claude_bytes.as_slice(),
            fresh,
            current,
            &record.claude,
            &mut current_handled,
            kept,
        )?;
        let parent_bytes: Vec<u8> = Path::new(TRASH_PARENT).as_os_str().as_bytes().to_vec();
        accept_the_adds_trash_folder(
            parent_bytes.as_slice(),
            fresh,
            current,
            &record.trash_parent,
            &mut current_handled,
            kept,
        )?;
        if let Some(manifest) = trash_manifest(clone_root, record)? {
            let trash_root: PathBuf = Path::new(TRASH_PARENT).join(manifest.name.as_str());
            let trash_root_bytes: Vec<u8> = trash_root.as_os_str().as_bytes().to_vec();
            let manifest_path: Vec<u8> = trash_root
                .join(MANIFEST_FILE_NAME)
                .as_os_str()
                .as_bytes()
                .to_vec();
            let Some(trash_root_entry) = current.get(trash_root_bytes.as_slice()) else {
                *kept = Some(KeptPathFact {
                    path: trash_root_bytes.clone(),
                    facts: None,
                });
                return Err(format!(
                    "the trash directory {} is missing",
                    trash_root.display()
                ));
            };
            if !trash_root_entry.is_dir {
                *kept = Some(KeptPathFact {
                    path: trash_root_bytes.clone(),
                    facts: Some(trash_root_entry.facts.clone()),
                });
                return Err(format!(
                    "the trash directory {} is not a folder",
                    trash_root.display()
                ));
            }
            if !current.contains_key(manifest_path.as_slice()) {
                *kept = Some(KeptPathFact {
                    path: manifest_path.clone(),
                    facts: None,
                });
                return Err(format!(
                    "the trash manifest {} is missing",
                    trash_root.join(MANIFEST_FILE_NAME).display()
                ));
            }
            current_handled.insert(trash_root_bytes.clone());
            current_handled.insert(manifest_path);
            for (index, moved) in manifest.entries.iter().enumerate() {
                let mut found_path: Option<Vec<u8>> = None;
                for (path, entry) in fresh.iter() {
                    if entry.is_dir && same_object(&entry.identity, moved) {
                        if found_path.is_some() {
                            return Err(format!(
                                "more than one folder of the fresh copy has the identity of trash entry d{index}"
                            ));
                        }
                        found_path = Some(path.clone());
                    }
                }
                let Some(fresh_path) = found_path else {
                    return Err(format!(
                        "no folder of the fresh copy has the identity of trash entry d{index}, so the trash cannot be explained"
                    ));
                };
                let entry_name: String = crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::entry_name(index);
                let trash_entry: Vec<u8> = trash_root
                    .join(entry_name.as_str())
                    .as_os_str()
                    .as_bytes()
                    .to_vec();
                if !current.contains_key(trash_entry.as_slice()) {
                    *kept = Some(KeptPathFact {
                        path: trash_entry.clone(),
                        facts: None,
                    });
                    return Err(format!(
                        "the trash entry {} is missing",
                        trash_root.join(entry_name.as_str()).display()
                    ));
                }
                let prefix_len: usize = fresh_path.len();
                for (path, entry) in fresh.iter() {
                    let mapped: Option<Vec<u8>> = if path == &fresh_path {
                        Some(trash_entry.clone())
                    } else if path.starts_with(fresh_path.as_slice())
                        && path.get(prefix_len) == Some(&b'/')
                    {
                        let mut joined: Vec<u8> = trash_entry.clone();
                        joined.extend_from_slice(&path[prefix_len..]);
                        Some(joined)
                    } else {
                        None
                    };
                    let Some(target) = mapped else {
                        continue;
                    };
                    let suffix: &[u8] = &path[prefix_len..];
                    let may_be_missing: bool = !entry.is_dir
                        && (suffix == b"/.git"
                            || has_stage_component(suffix)
                            || has_stage_component(path));
                    fresh_handled.insert(path.clone());
                    match current.get(target.as_slice()) {
                        Some(found) => {
                            if found.facts != entry.facts {
                                *kept = Some(KeptPathFact {
                                    path: target.clone(),
                                    facts: Some(found.facts.clone()),
                                });
                                return Err(format!(
                                    "{} differs from the fresh copy under trash entry {}",
                                    String::from_utf8_lossy(path.as_slice()),
                                    entry_name
                                ));
                            }
                            current_handled.insert(target);
                        }
                        None if may_be_missing => {}
                        None => {
                            *kept = Some(KeptPathFact {
                                path: target.clone(),
                                facts: None,
                            });
                            return Err(format!(
                                "{} is missing under trash entry {}",
                                String::from_utf8_lossy(path.as_slice()),
                                entry_name
                            ));
                        }
                    }
                }
            }
        }
    }
    if let Some(changes) = restore {
        for path in &changes.absent {
            if let Some(found) = current.get(path.as_slice()) {
                *kept = Some(KeptPathFact {
                    path: path.clone(),
                    facts: Some(found.facts.clone()),
                });
                return Err(format!(
                    "{} is present although the restore record says it was removed",
                    String::from_utf8_lossy(path.as_slice())
                ));
            }
            let mut prefix: Vec<u8> = path.clone();
            prefix.push(b'/');
            for fresh_path in fresh.keys() {
                if fresh_path == path || fresh_path.starts_with(prefix.as_slice()) {
                    fresh_handled.insert(fresh_path.clone());
                }
            }
        }
        for restored in &changes.present {
            if !current.contains_key(restored.path.as_slice()) {
                *kept = Some(KeptPathFact {
                    path: restored.path.clone(),
                    facts: None,
                });
                return Err(format!(
                    "{} is missing although the restore record says the restore wrote it",
                    String::from_utf8_lossy(restored.path.as_slice())
                ));
            }
            let Some(now) = stat_fields(clone_root, restored.path.as_slice()) else {
                return Err(format!(
                    "{} cannot be examined for the restore record",
                    String::from_utf8_lossy(restored.path.as_slice())
                ));
            };
            let same: bool = now.ctime_seconds == restored.stored.ctime_seconds
                && now.ctime_nanos == restored.stored.ctime_nanos
                && now.mtime_seconds == restored.stored.mtime_seconds
                && now.mtime_nanos == restored.stored.mtime_nanos
                && now.ino == restored.stored.ino
                && now.uid == restored.stored.uid
                && now.gid == restored.stored.gid
                && now.size == restored.stored.size;
            if !same {
                let mut changed_facts: Option<Vec<u8>> = None;
                if let Some(entry) = current.get(restored.path.as_slice()) {
                    changed_facts = Some(entry.facts.clone());
                }
                *kept = Some(KeptPathFact {
                    path: restored.path.clone(),
                    facts: changed_facts,
                });
                return Err(format!(
                    "{} changed since the restore wrote it",
                    String::from_utf8_lossy(restored.path.as_slice())
                ));
            }
            fresh_handled.insert(restored.path.clone());
            current_handled.insert(restored.path.clone());
        }
    }
    for (path, entry) in fresh.iter() {
        if fresh_handled.contains(path) {
            continue;
        }
        let Some(found) = current.get(path.as_slice()) else {
            *kept = Some(KeptPathFact {
                path: path.clone(),
                facts: None,
            });
            return Err(format!(
                "{} is missing from the clone",
                String::from_utf8_lossy(path.as_slice())
            ));
        };
        if found.facts != entry.facts {
            *kept = Some(KeptPathFact {
                path: path.clone(),
                facts: Some(found.facts.clone()),
            });
            return Err(format!(
                "{} differs from the fresh copy",
                String::from_utf8_lossy(path.as_slice())
            ));
        }
        current_handled.insert(path.clone());
    }
    for (path, entry) in current.iter() {
        if !current_handled.contains(path.as_slice()) {
            *kept = Some(KeptPathFact {
                path: path.clone(),
                facts: Some(entry.facts.clone()),
            });
            return Err(format!(
                "{} is not in the fresh copy and no record explains it",
                String::from_utf8_lossy(path.as_slice())
            ));
        }
    }
    return Ok(());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_origin_changes_tests.rs"]
mod tests;
