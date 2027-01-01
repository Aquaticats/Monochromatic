//! What:
//!  Reads the stage's manifest and checks that it holds every path the journal says was claimed.
//! Why:
//!  A claim the stage lacks means the stage is not the one the journal describes,
//!  and nothing may be installed from it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entries = collectEntryManifest(stageRoot, selectedRoots);
//! for (const claim of intended) if (!has(entries, claim)) throw ...;
//! return entries;
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_names_and_shapes::PendingJournal;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_manifest::{
    WorktreeCopyEntry,
    collect_entry_manifest,
};
use std::collections::BTreeSet;
use std::path::Path;

/// What:
///  Read the stage's manifest and check that it holds every path the journal says was claimed.
/// Why:
///   A claim the stage lacks means the stage is not the one the journal describes,
/// and nothing may be installed from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = collectEntryManifest(stageRoot, selectedRoots); for (const claim of intended) if (!has(entries, claim)) throw ...; return entries;
/// ```
pub(super) fn stage_entries_holding_intents(
    pending: &PendingJournal,
    stage_root: &Path,
    intended: &BTreeSet<Vec<u8>>,
) -> Result<Vec<WorktreeCopyEntry>, WorktreeCopyError> {
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(stage_root, pending.journal.selected_roots.as_slice(), &[])?;
    let mut present: BTreeSet<&[u8]> = BTreeSet::new();
    for entry in &entries {
        present.insert(entry.relative_path.as_slice());
    }
    for claim in intended {
        if !present.contains(claim.as_slice()) {
            let message: String = format!(
                "monochromatic-git-policy-cli: worktree-copy journal intent is absent from private stage {}.",
                quote(pending.journal.stage_root.to_string_lossy().as_ref())
            );
            return Err(
                crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::failure_with_cause(
                    message.as_str(),
                    None,
                ),
            );
        }
    }
    return Ok(entries);
}
