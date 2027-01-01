//! What:
//!  Decide whether one folder the leave-out record names may pass the fresh-copy comparison.
//! Why:
//!  The comparison lets the add's own `.claude` and `.claude/cli-git-trash` folders pass when the fresh copy lacks them,
//!  but a file,
//!  a link or a folder the leave-out did not make there belongs to a person and must keep the tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! acceptTheAddsTrashFolder(pathBytes, fresh, current, recorded, currentHandled, kept);
//! ```

use super::add_proof_kept_path::KeptPathFact;
use super::add_proof_origin_records::RecordedTrashFolder;
use super::add_proof_origin_tree_walk::TreeEntry;
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// What:
///  Let one of the add's trash folders pass
///  when it is the folder the leave-out recorded and the fresh copy lacks it.
/// Why:
///  A file,
///  a link,
///  another kind of entry or a folder the leave-out did not make there is a person's,
///  and destroying the clone would destroy it;
///  the contents of the folder are still compared like every other path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!fresh.has(path) && current.has(path)) {
///   const entry = current.get(path);
///   if (!entry.isDir || recorded === 'absent' || recorded.present !== entry.facts) throw keep(path);
///   handled.add(path);
/// }
/// ```
pub(super) fn accept_the_adds_trash_folder(
    path_bytes: &[u8],
    fresh: &BTreeMap<Vec<u8>, TreeEntry>,
    current: &BTreeMap<Vec<u8>, TreeEntry>,
    recorded: &RecordedTrashFolder,
    current_handled: &mut BTreeSet<Vec<u8>>,
    kept: &mut Option<KeptPathFact>,
) -> Result<(), String> {
    if fresh.contains_key(path_bytes) {
        return Ok(());
    }
    let Some(entry) = current.get(path_bytes) else {
        return Ok(());
    };
    let shown: std::borrow::Cow<'_, str> = String::from_utf8_lossy(path_bytes);
    if !entry.is_dir {
        *kept = Some(KeptPathFact {
            path: path_bytes.to_vec(),
            facts: Some(entry.facts.clone()),
        });
        return Err(format!("{shown} is not the folder the leave-out made"));
    }
    match recorded {
        RecordedTrashFolder::Unknown => {}
        RecordedTrashFolder::Absent => {
            *kept = Some(KeptPathFact {
                path: path_bytes.to_vec(),
                facts: Some(entry.facts.clone()),
            });
            return Err(format!("{shown} is a folder the leave-out did not make"));
        }
        RecordedTrashFolder::Present(facts) if facts != &entry.facts => {
            *kept = Some(KeptPathFact {
                path: path_bytes.to_vec(),
                facts: Some(entry.facts.clone()),
            });
            return Err(format!(
                "{shown} differs from the folder the leave-out made"
            ));
        }
        RecordedTrashFolder::Present(_) => {}
    }
    current_handled.insert(path_bytes.to_vec());
    return Ok(());
}
