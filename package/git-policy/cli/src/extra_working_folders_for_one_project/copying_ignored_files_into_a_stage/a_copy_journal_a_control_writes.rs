//! What:
//!  The pending journal a running copy of a worktree's ignored state leaves,
//!  which a control writes so a folder at a freed name is shown to be that writer's leftovers.
//! Why:
//!  A removal takes a folder at the name it freed only when every name in it is one a record of this
//!  wrapper says one of its own writers writes there,
//!  and the copy's journal is the record that names most of them.
//!  The helper sits in the shared test support because the look and the forwarded route both need
//!  such a record and the journal's own writer is the only one that may publish it:
//!  a control that spelled the record's bytes itself would be a second reader of a grammar a record
//!  another release wrote is refused by.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await aCopyLeavesItsJournal({ commonDir, destinationRoot, selectedRoots: ['node_modules'] });
//! ```

// What:     `use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::{create_journal_for, …};` imports the writer of the
//           journal a copy leaves before it touches a destination.
// Why:      The record is published the way the copy publishes it, so the control's folder is shown by
//           the record the release itself writes and reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createJournalFor } from '../worktree_copy_journal';
// ```
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::create_journal_for;
// What:     `use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner;` imports the owner a journal's name
//           carries, which is this process while the control runs.
// Why:      A journal names its owner, and a control that wrote a name without an owner would write a
//           record no writer writes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { currentCopyOwner } from '../worktree_copy_owner';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner;
// What:     `use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_snapshot::StagedSnapshot;` imports the staged copy a
//           journal is written from.
// Why:      The journal is created beside a snapshot, and a control that names the ignored roots names
//           the whole of what its copy would put at the destination.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { StagedSnapshot } from '../worktree_copy_stage_snapshot';
// ```
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_snapshot::StagedSnapshot;
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned sibling.
// Why:      The destination and the stage container are built here as owned paths and read as borrowed
//           ones.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The name of the private stage container a control's copy would make beside its destination.
/// Why:
///  A journal's bytes name that container and the payload inside it,
///  and the reader refuses a record whose stage does not lie beside the destination under this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAGE_CONTAINER_NAME = '.cli-git-worktree-copy-0000000000a1';
/// ```
const STAGE_CONTAINER_NAME: &str = ".cli-git-worktree-copy-0000000000a1";

/// What:
///  The journal a copy of a worktree's ignored state leaves before it touches the destination,
///  naming the ignored roots it is copying there.
/// Why:
///  A control that needs a folder shown to be a writer's own leftovers stands where the copy stands:
///  the copy writes its journal before its first entry,
///  so the record exists while the folder it leaves does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCopyLeavesItsJournal(commonDir: string, destinationRoot: string, selectedRoots: string[]): void;
/// ```
pub(crate) fn a_copy_leaves_its_journal(
    common_dir: &Path,
    destination_root: &Path,
    selected_roots: &[&[u8]],
) {
    // What:     the folder the record says a copy stands in, beside the destination and under the
    //           prefix the reader insists on.
    // Why:      the journal's bytes are refused unless the stage container lies beside the destination it
    //           fills.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const container = join(dirname(destinationRoot), STAGE_CONTAINER_NAME);
    // ```
    let container: PathBuf = destination_root
        .parent()
        .expect("the freed name stands in a folder")
        .join(STAGE_CONTAINER_NAME);
    // What:     the staged copy one journal is written from.
    // Why:      the writer takes a snapshot rather than loose fields, and a control with no entries stages
    //           only the roots it names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot: StagedSnapshot = { entries: [], selectedRoots, sourceRoot, stageContainer: container, stageRoot: join(container, 'payload'), unreadable: [], uncopiable: [], unsettled: [], otherFileSystem: [], mountTableUnreadable: [] };
    // ```
    let snapshot: StagedSnapshot = StagedSnapshot {
        entries: Vec::new(),
        selected_roots: selected_roots
            .iter()
            .map(|root: &&[u8]| {
                return root.to_vec();
            })
            .collect(),
        source_root: destination_root
            .parent()
            .expect("the freed name stands in a folder")
            .to_path_buf(),
        stage_container: container.clone(),
        stage_root: container.join("payload"),
        unreadable: Vec::new(),
        uncopiable: Vec::new(),
        unsettled: Vec::new(),
        other_file_system: Vec::new(),
        mount_table_unreadable: Vec::new(),
    };
    // What:     the process the record names as the copy's owner, which is this one while the control runs.
    // Why:      a name without an owner is a name no writer writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = currentCopyOwner(); // throws -> the control cannot name a writer
    // ```
    let owner = current_copy_owner().expect("this process names itself");
    create_journal_for(common_dir, destination_root, &snapshot, &owner)
        .expect("the journal a running copy writes");
}
