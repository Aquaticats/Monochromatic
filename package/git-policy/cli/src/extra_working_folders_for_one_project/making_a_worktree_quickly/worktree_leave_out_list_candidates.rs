//! What:
//!  The kept-list files standing in the record folder,
//!  each named with its slot and snapshot identity,
//!  newest snapshot first.
//! Why:
//!  The add tries the newest lists first,
//!  and a file whose name the wrapper did not write is not one of its lists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const candidates = candidateLists(home); // [{ slot, snapshot, path }]
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    SnapshotIdentity,
    list_file_owner,
};
use std::path::{
    Path,
    PathBuf,
};

/// What one candidate list file holds in its name.
pub(crate) struct Candidate {
    /// The slot whose record the list sits beside.
    pub(crate) slot: String,
    /// The snapshot identity the file name and header must agree on.
    pub(crate) snapshot: SnapshotIdentity,
    /// The list file's path.
    pub(crate) path: PathBuf,
}

/// Orders two candidates by snapshot transaction group,
/// then GUID,
/// newest first.
fn newest_snapshot_first(
    left: &Candidate,
    right: &Candidate,
) -> std::cmp::Ordering {
    let by_txg: std::cmp::Ordering = right
        .snapshot
        .creation_txg
        .cmp(&left.snapshot.creation_txg);
    return match by_txg {
        std::cmp::Ordering::Equal => right.snapshot.guid.cmp(&left.snapshot.guid),
        other => other,
    };
}

/// The list files in `home`,
/// newest snapshot first.
pub(crate) fn candidate_lists(home: &Path) -> Result<Vec<Candidate>, String> {
    let listing = match std::fs::read_dir(home) {
        Ok(listing) => listing,
        Err(error) => {
            return Err(format!(
                "the record folder {} cannot be listed ({error})",
                home.display()
            ));
        }
    };
    let mut candidates: Vec<Candidate> = Vec::new();
    for item in listing {
        let entry = match item {
            Ok(entry) => entry,
            Err(error) => {
                return Err(format!(
                    "the record folder {} cannot be listed ({error})",
                    home.display()
                ));
            }
        };
        let Some(name) = entry.file_name().to_str().map(String::from) else {
            continue;
        };
        let Some((slot, snapshot)) = list_file_owner(name.as_str()) else {
            continue;
        };
        candidates.push(Candidate {
            slot,
            snapshot,
            path: entry.path(),
        });
    }
    candidates.sort_by(newest_snapshot_first);
    return Ok(candidates);
}
