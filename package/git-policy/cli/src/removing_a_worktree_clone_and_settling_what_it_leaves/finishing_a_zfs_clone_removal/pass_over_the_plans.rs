//! What:
//!  The finish pass itself:
//!  one look at the destruction plan folder,
//!  every plan in it taken as far as its own state allows,
//!  and the folder removed when it is empty.
//! Why:
//!  The pass runs before every forwarded command,
//!  in the place the wrapper already finishes an interrupted destroy,
//!  and its subject is a plan whose head is `gone` and whose binding's files still stand
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The finish pass that settles a registration";
//!  `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 16).
//!  Nothing here creates the folder,
//!  moves a record aside or writes into one:
//!  a plan that does not read is reported and left,
//!  and a foreign entry is never read.
//!  A forwarded command runs it before its own work,
//!  which is the wiring `what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/wrapped_command_notices_snapshots_and_manual_push.rs` holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines: string[] = finishTheRemovalPlans(pass);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_on_one_plan::finish_one_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_refusal_lines::{
    the_entry_is_no_plan_name,
    the_folder_could_not_be_listed,
    the_plan_was_not_read,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_pass_seams::FinishPass;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_plans_folder::{
    FolderLook,
    remove_the_folder_when_empty,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::{
    is_a_plan_entry,
    read_the_plan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_failed_acts_receipt_line::the_failed_acts_line_beside_a_plan_file;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Every line this pass prints for one repository,
///  after it has taken every plan as far as its state allows.
/// Why:
///  The pass is a look before a person's own command,
///  so its lines are returned to that command rather than printed here,
///  and a repository with no plan folder costs one look and prints nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = finishTheRemovalPlans(pass);
/// ```
pub(crate) fn finish_the_removal_plans(
    pass: &FinishPass<'_>,
    traces: &ForcedActTraces,
) -> Vec<String> {
    let folder: PathBuf = plans_folder(pass.common_dir);
    let mut lines: Vec<String> = Vec::new();
    let names: Vec<std::ffi::OsString> = match pass.folder.look(folder.as_path()) {
        FolderLook::NoFolder => return lines,
        FolderLook::NotAFolder {
            said,
        } => {
            lines.push(the_folder_could_not_be_listed(
                folder.as_path(),
                said.as_str(),
            ));
            return lines;
        }
        FolderLook::Entries(found) => found,
    };
    for name in &names {
        finish_one_entry(pass, folder.as_path(), name.as_os_str(), &mut lines);
    }
    // What: the one line about a forced act of this slot that stopped short, for every plan this pass left standing.
    // Why:  the plan is the state that line is read from,
    //       so it is asked after the pass has taken every plan as far as its state allows:
    //       a plan this pass ended is gone from the folder,
    //       and every plan still there is one a person's next command resumes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of names) lines.push(...(theFailedActsLine(folder + '/' + name, receipts) ?? []));
    // ```
    for name in &names {
        let path: PathBuf = folder.join(name);
        if let Some(line) = the_failed_acts_line_beside_a_plan_file(path.as_path(), traces) {
            lines.push(line);
        }
    }

    // A folder a kill left empty between a plan's unlink and the folder's removal goes here, and an
    // empty folder is the whole of what this call can remove: a folder that still holds a record
    // answers `ENOTEMPTY` and stays.
    remove_the_folder_when_empty(folder.as_path());
    return lines;
}

/// One entry of the folder:
/// a plan read under its own name,
/// or the line for an entry that is not one.
/// Why:
///  A reader that guessed at a foreign entry would read a person's file as a removal's record,
///  and a plan that cannot be read is never moved or removed,
///  so each case stops here with its own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finishOneEntry(pass, folder, name, lines);
/// ```
fn finish_one_entry(
    pass: &FinishPass<'_>,
    folder: &Path,
    name: &OsStr,
    lines: &mut Vec<String>,
) {
    let path: PathBuf = folder.join(name);
    let Some(spelled) = name.to_str() else {
        lines.push(the_entry_is_no_plan_name(path.as_path()));
        return;
    };
    if !is_a_plan_entry(spelled) {
        lines.push(the_entry_is_no_plan_name(path.as_path()));
        return;
    }
    let guid: DatasetGuid = match DatasetGuid::parse(spelled) {
        Ok(found) => found,
        Err(refusal) => {
            lines.push(the_plan_was_not_read(
                path.as_path(),
                refusal.message().as_str(),
            ));
            return;
        }
    };
    let plan: DestructionPlan = match read_the_plan(pass.common_dir, guid) {
        Ok(found) => found,
        Err(not_read) => {
            lines.push(the_plan_was_not_read(
                path.as_path(),
                not_read.message(path.as_path()).as_str(),
            ));
            return;
        }
    };
    finish_one_plan(pass, &plan, path.as_path(), lines);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "pass_over_the_plans_tests.rs"]
mod tests;
