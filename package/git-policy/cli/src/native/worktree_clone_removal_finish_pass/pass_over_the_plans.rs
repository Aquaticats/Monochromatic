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
//!  which is the wiring `invocation/wrapped_command_notices_snapshots_and_manual_push.rs` holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines: string[] = finishTheRemovalPlans(pass);
//! ```

use crate::worktree_clone_binding_record::registration_home::plans_folder;
use crate::worktree_clone_mount_protocol::clone_mount_receipts_folder::ReceiptsFolder;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_removal_finish_pass::pass_on_one_plan::finish_one_plan;
use crate::worktree_clone_removal_finish_pass::pass_refusal_lines::{
    the_entry_is_no_plan_name,
    the_folder_could_not_be_listed,
    the_plan_was_not_read,
};
use crate::worktree_clone_removal_finish_pass::the_pass_seams::FinishPass;
use crate::worktree_clone_removal_finish_pass::the_plans_folder::{
    FolderLook,
    ThePlansFolder,
    remove_the_folder_when_empty,
};
use crate::worktree_clone_removal_proof_and_plan::plan_reading::{
    is_a_plan_entry,
    read_the_plan,
};
use crate::worktree_clone_removal_proof_and_plan::plan_record::DestructionPlan;
use crate::worktree_clone_removal_proof_and_plan::the_failed_acts_receipt_line::the_failed_acts_line_beside_a_plan_file;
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
pub fn finish_the_removal_plans(pass: &FinishPass<'_>) -> Vec<String> {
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

    // A folder a kill left empty between a plan's unlink and the folder's removal goes here, and an
    // empty folder is the whole of what this call can remove: a folder that still holds a record
    // answers `ENOTEMPTY` and stays.
    remove_the_folder_when_empty(folder.as_path());
    return lines;
}

/// What:
///  The folder one command reads,
///  and the receipts it reads beside them,
///  which are the two places a line about an act that stopped short comes from.
/// Why:
///  The folder is the pass's own look,
///  and the receipts folder is the root handler's,
///  so a control that may write neither hands in both,
///  and the release's own call names the live ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheStandingPlansACommandReads = { commonDir: string; folder: ThePlansFolder; receipts: ReceiptsFolder };
/// ```
pub(crate) struct TheStandingPlansACommandReads<'a> {
    /// The repository's common Git directory,
    /// whose plan folder holds the records.
    pub(crate) common_dir: &'a Path,
    /// The plan folder as the command's own pass looks at it,
    /// which is one look and no open when the repository has no plans.
    pub(crate) folder: &'a dyn ThePlansFolder,
    /// The folder the act's child files its receipt in.
    pub(crate) receipts: &'a ReceiptsFolder,
}

/// What:
///  One line for every plan still standing in the folder,
///  about the act whose child did not finish,
///  and nothing for a plan that has no such receipt.
/// Why:
///  The plan is the state this line is read from,
///  and the pass runs before every forwarded command,
///  so a plan a person's own command still resumes says its line again on that
///  command and no longer once the plan is ended
///  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
///  "Whether a failure in the detached child is printed by the next command",
///  way B).
///  It is read after the pass has taken every plan as far as its state allows,
///  so a plan whose head is `gone` is ended before this look and says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = standingPlans(ask).flatMap((planPath) => theFailedActsLine(planPath, ask.receipts) ?? []);
/// ```
pub(crate) fn the_failed_acts_lines_beside_the_plans(
    ask: &TheStandingPlansACommandReads<'_>
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let folder: PathBuf = plans_folder(ask.common_dir);
    // What: the folder's entries as this command's own pass lists them, which is the look the pass itself took.
    // Why:  a repository with no plan folder costs one look and prints nothing, and a folder that cannot be listed is a
    //       sentence the pass already said.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = ask.folder.look(folder); // NoFolder | NotAFolder | Entries
    // ```
    let names: Vec<std::ffi::OsString> = match ask.folder.look(folder.as_path()) {
        FolderLook::NoFolder => return lines,
        FolderLook::NotAFolder {
            said: _said,
        } => return lines,
        FolderLook::Entries(found) => found,
    };
    for name in &names {
        // What: the entry's name as text, or nothing when it is not text and so names no plan.
        // Why:  the plan's grammar names its file in decimal digits, which are text or nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spelled = name.toStringIfText(); if (spelled === undefined) continue;
        // ```
        let Some(spelled) = name.to_str() else {
            continue;
        };
        if !is_a_plan_entry(spelled) {
            continue;
        }
        let path: PathBuf = folder.join(name);
        if let Some(line) = the_failed_acts_line_beside_a_plan_file(path.as_path(), ask.receipts) {
            lines.push(line);
        }
    }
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
