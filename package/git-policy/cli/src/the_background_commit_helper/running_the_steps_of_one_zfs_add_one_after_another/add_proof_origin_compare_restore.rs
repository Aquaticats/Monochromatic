//! What:
//!  Check the restore record's absent and written paths against the walked trees.
//! Why:
//!  The restore record explains the paths the add wrote back,
//!  so any other fact at those paths,
//!  or any missing written path,
//!  keeps the tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! checkRestoreChanges(cloneRoot, fresh, current, changes, freshHandled, currentHandled, kept);
//! ```

use super::add_proof_kept_path::KeptPathFact;
use super::add_proof_origin_restore_records::RestoreChanges;
use super::add_proof_origin_tree_walk::TreeEntry;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::stat_fields;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::path::Path;

/// What:
///  Check every absent and written path of one restore record against the fresh and current trees.
/// Why:
///  The record is the add's only claim on a path it wrote back,
///  so a path still present,
///  missing or changed since the restore keeps the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const path of changes.absent) { if (current.has(path)) throw keep(path); freshHandled.add(path); }
/// for (const restored of changes.present) { if (!current.has(restored.path)) throw keep(restored.path); if (!sameStat(current, restored)) throw keep(restored.path); }
/// ```
pub(super) fn check_restore_changes(
    clone_root: &Path,
    fresh: &BTreeMap<Vec<u8>, TreeEntry>,
    current: &BTreeMap<Vec<u8>, TreeEntry>,
    changes: &RestoreChanges,
    fresh_handled: &mut BTreeSet<Vec<u8>>,
    current_handled: &mut BTreeSet<Vec<u8>>,
    kept: &mut Option<KeptPathFact>,
) -> Result<(), String> {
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
    return Ok(());
}
