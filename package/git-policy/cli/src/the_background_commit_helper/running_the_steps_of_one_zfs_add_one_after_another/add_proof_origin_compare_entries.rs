//! What:
//!  Judge two walked trees against the add's records.
//! Why:
//!  The fresh-copy comparison accepts only differences the add's own records explain,
//!  and keeping that judgement apart from the walk lets a control hand it folder facts made by hand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = compareWalkedTrees({ cloneRoot, fresh, current, freshRootEntry, currentRootEntry, leftOut, restore });
//! ```

use super::add_proof_kept_path::KeptPathFact;
use super::add_proof_origin_compare_restore::check_restore_changes;
use super::add_proof_origin_folder_entries::{
    folder_and_everything_below,
    folders_by_inode,
};
use super::add_proof_origin_records::{
    LeftOutChanges,
    trash_manifest,
};
use super::add_proof_origin_restore_records::RestoreChanges;
use super::add_proof_origin_trash_folder::accept_the_adds_trash_folder;
use super::add_proof_origin_tree_walk::{
    TreeEntry,
    has_stage_component,
    same_object,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::{
    MANIFEST_FILE_NAME,
    TRASH_PARENT,
};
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
    /// The paths the fill's clean was about to remove.
    pub(super) clean_removes: &'a [Vec<u8>],
}

/// What:
///  Record and name one entry of the clone that the fresh copy lacks and no record explains.
///  `&mut Option<...>` lends the slot the kept path is written into.
/// Why:
///  Two judgements of the comparison say the same of such an entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEntryNoRecordExplains(path, entry, kept): string
/// ```
fn the_entry_no_record_explains(
    path: &[u8],
    entry: &TreeEntry,
    kept: &mut Option<KeptPathFact>,
) -> String {
    // `to_vec` and `clone` copy the borrowed bytes into the record.
    *kept = Some(KeptPathFact {
        path: path.to_vec(),
        facts: Some(entry.facts.clone()),
    });
    // `from_utf8_lossy` reads the bytes as text, with a mark for what is not UTF-8.
    return format!(
        "{} is not in the fresh copy and no record explains it",
        String::from_utf8_lossy(path)
    );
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
        clean_removes,
    } = trees;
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
            let folders: BTreeMap<u64, Vec<&Vec<u8>>> = folders_by_inode(fresh);
            for (index, moved) in manifest.entries.iter().enumerate() {
                let mut found_path: Option<Vec<u8>> = None;
                let same_inode: &[&Vec<u8>] = folders.get(&moved.inode).map_or(&[], Vec::as_slice);
                for path in same_inode {
                    if same_object(&fresh[*path].identity, moved) {
                        if found_path.is_some() {
                            return Err(format!(
                                "more than one folder of the fresh copy has the identity of trash entry d{index}"
                            ));
                        }
                        found_path = Some(path.to_vec());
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
                for (path, entry) in folder_and_everything_below(fresh, fresh_path.as_slice()) {
                    let mut target: Vec<u8> = trash_entry.clone();
                    target.extend_from_slice(&path[prefix_len..]);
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
        check_restore_changes(
            clone_root,
            fresh,
            current,
            changes,
            &mut fresh_handled,
            &mut current_handled,
            kept,
        )?;
    }
    // What the fill's own clean removed is no difference. Only this last judgement passes it over, so the folders the
    //  leave-out moved are still found by their identity. A path the list names that stands in the clone is judged like
    //  every other.
    for removed in clean_removes {
        if current.contains_key(removed.as_slice()) {
            continue;
        }
        for (path, _) in folder_and_everything_below(fresh, removed.as_slice()) {
            fresh_handled.insert(path.clone());
        }
    }
    // What is new is named before what changed: a file written into a folder also changes that folder's times,
    //  and the file is what a person looks for.
    for (path, entry) in current.iter() {
        if !current_handled.contains(path.as_slice()) && !fresh.contains_key(path.as_slice()) {
            return Err(the_entry_no_record_explains(path, entry, kept));
        }
    }
    // What is gone is named next, for the same reason: taking a file out of a folder changes that folder's times.
    for path in fresh.keys() {
        if !fresh_handled.contains(path) && !current.contains_key(path.as_slice()) {
            *kept = Some(KeptPathFact {
                path: path.clone(),
                facts: None,
            });
            return Err(format!(
                "{} is missing from the clone",
                String::from_utf8_lossy(path.as_slice())
            ));
        }
    }
    // Files before folders among what changed. An array of two answers is walked in its order.
    for folders in [false, true] {
        for (path, entry) in fresh.iter() {
            if entry.is_dir != folders || fresh_handled.contains(path) {
                continue;
            }
            // Every entry left has a counterpart, so `if let Some(found)` only unwraps it.
            if let Some(found) = current.get(path.as_slice())
                && found.facts != entry.facts
            {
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
    }
    for (path, entry) in current.iter() {
        if !current_handled.contains(path.as_slice()) {
            return Err(the_entry_no_record_explains(path, entry, kept));
        }
    }
    // The top folder is judged last: anything written at the top changes its times and was named by now.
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
    return Ok(());
}
