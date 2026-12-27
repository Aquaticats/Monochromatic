//! What:
//!  Relink the copied package state of a new worktree inside the commit service,
//! after the add that queued it has returned.
//! Why:
//!  The add writes what the worktree needs and returns
//! (`package_repair_relink.rs`),
//! so the two tools that rewrite link layouts in place are the service's work:
//! pnpm's own `install --offline --frozen-lockfile` for the new depth,
//! and the toolchain program's `install --frozen-lockfile` for the new checkout
//! (`chromapm`).
//! Both runs keep every guarantee the add gave them:
//! each tool's own command,
//! the same quiet window and the same ceiling,
//! and a run that fails names the tool and the tool's own words.
//! A failure is answered with a retry rather than given up on after one try:
//! two installers can meet in one worktree's `node_modules`,
//! and pnpm answers that with a failure that passes when it runs alone.
//! The record's own count of tries bounds the retries,
//! the reason the last try gave is kept beside the record,
//! and the last try leaves a notice in the worktree naming what failed and the commands the record asked for.
//! A tool the service cannot find is a failure that says so,
//! as a missing tool was a line of the add and never its failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await relinkAwaiting(item); // for each tool of the record: run its own frozen install in the worktree
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_pnpm::repair_pnpm_awaiting;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job_worktree_proof::{
    HeldWorktree,
    refusal_of_a_replaced_or_unregistered_worktree,
    verdict_for_a_refusal,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::{
    RelinkEntry,
    SearchPathOfTheAdd,
    decode,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::repair_toolchain_awaiting;

/// Tag used for diagnostics from this module.
const TAG: &str = "packageRepairRelinkJob";

/// What:
///  Leave the relink whole and pending while the worktree's clone is not mounted.
/// Why:
///  The tools rewrite link layouts inside the worktree,
///  and the bare folder below an unmounted
///  clone is not the worktree.
fn waiting_for_the_mount(root: &std::path::Path) -> Option<Verdict> {
    match crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::standing_before_a_service_write(root) {
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::Writable => None,
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::UnmountedClone {
            clone_dataset,
        } => {
            let line: String = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::pending_line(root, clone_dataset.as_str());
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(line.as_str());
            Some(Verdict::Retry(line))
        }
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::Unreadable {
            reason,
        } => {
            let line: String = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::unreadable_line(root, reason.as_str());
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(line.as_str());
            Some(Verdict::Retry(line))
        }
    }
}

/// What:
///  Run one tool's repair in the worktree,
/// awaited by the service's round.
/// Why:
///   The two tools are one call each,
/// and which one runs is the record's choice,
/// so the match stands where the record is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = (tool, root, environment) => tool === 'pnpm' ? repairPnpmAwaiting(root, environment) : repairToolchainAwaiting(root, environment);
/// ```
async fn relink_one(
    tool: RelinkTool,
    root: &std::path::Path,
    environment: &RepairEnvironment,
    the_program: &std::sync::Arc<dyn TheProgramsOwnPartOfARepair>,
) -> Option<Finding> {
    return match tool {
        RelinkTool::Pnpm => repair_pnpm_awaiting(root, environment).await,
        RelinkTool::Toolchain => repair_toolchain_awaiting(root, environment, the_program).await,
    };
}

/// What:
///  Relink every tool one record names,
/// awaited by the service's round,
/// with the bounds and the search path the program hands in,
/// and the add's own search path taken from the record.
/// Why:
///   The add no longer does this work;
/// the record says which worktree and which tools,
/// so no decision of the add is repeated here.
/// One tool that fails does not stop the next,
/// and the verdict names every tool that failed.
/// The environment arrives as a value,
/// because a library that read the process for the program's own bounds could not stand beside another program.
/// The tools' programs and bounds come from the process a service runs in,
/// which a control cannot choose for the test binary;
/// the search path is the add's when it recorded one,
/// because that is the path the owner decided the repair resolves on,
/// and the service's own path need hold no pnpm or another one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function relinkWith(item, environment): Promise<Verdict>;
/// ```
pub(crate) async fn relink_with(
    item: &WorkItem,
    environment: &RepairEnvironment,
) -> Verdict {
    let entry: RelinkEntry = match decode(item.parent.as_str()) {
        Ok(decoded) => decoded,
        Err(reason) => return Verdict::Failed(reason),
    };
    if entry.root != item.repository {
        return Verdict::Skipped(format!(
            "the record names {} as its worktree and {} in its payload, so neither was touched",
            item.repository.display(),
            entry.root.display()
        ));
    }
    if let Some(verdict) = waiting_for_the_mount(entry.root.as_path()) {
        return verdict;
    }
    let held: HeldWorktree = match HeldWorktree::open(entry.root.as_path()) {
        Ok(opened) => opened,
        Err(refusal) => return verdict_for_a_refusal(refusal),
    };
    let as_the_add_left_it: RepairEnvironment = environment_as_the_add_left_it(&entry, environment);
    // What: the program's own part of the repair, which the toolchain lane asks for a notice a killed pass left.
    // Why:  this service process is a program of its own, so it builds the one value the lane takes rather than reading
    //       it from anywhere else.
    let the_program: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_hand_over::the_repair_served_by_this_program();
    let mut failures: Vec<String> = Vec::new();
    let mut repaired: usize = 0;
    let mut done_note: Option<String> = None;
    for tool in &entry.tools {
        // The tool before this one can take a minute, so the directory the record names is proved again here: a worktree
        //  removed and replaced meanwhile is another directory, whatever its pointer says.
        if let Some(verdict) = waiting_for_the_mount(entry.root.as_path()) {
            return verdict;
        }
        if let Some(verdict) = refusal_of_a_replaced_or_unregistered_worktree(item, &entry, &held) {
            return verdict;
        }
        match relink_one(*tool, held.path(), &as_the_add_left_it, &the_program).await {
            // The worktree no longer needs this tool, which a person's own command may have seen to.
            None => debug(
                TAG,
                format!(
                    "{}: {} had nothing to relink",
                    entry.root.display(),
                    tool.name()
                )
                .as_str(),
            ),
            Some(Finding {
                outcome: Outcome::Repaired {
                    ..
                },
                note,
                ..
            }) => {
                repaired += 1;
                // What: the note a successful relink leaves for its record, naming any package fetched online.
                // Why:  the service's verdict carries it to settlement so the done record keeps it.
                // In TS: `if (note) doneNote = note;`
                if note.is_some() {
                    done_note = note;
                }
            }
            // A service runs the tool inline. Another hand-over would leave the result unproved.
            Some(Finding {
                outcome:
                    Outcome::Queued {
                        detail,
                        ..
                    },
                ..
            }) => failures.push(format!(
                "{}: another job was queued instead of running the tool ({detail})",
                tool.name()
            )),
            Some(Finding {
                outcome:
                    Outcome::Failed {
                        reason,
                        ..
                    },
                ..
            }) => failures.push(format!("{}: {reason}", tool.name())),
        }
    }
    debug(
        TAG,
        format!(
            "{}: {repaired} relinked, {} failed",
            entry.root.display(),
            failures.len()
        )
        .as_str(),
    );
    return match failures.first() {
        // What: a clean run, with the note a finished relink record keeps when there is one.
        // Why:  a successful run after an online fetch says so in the done record as well as the journal line.
        // In TS: `return doneNote ? { kind: 'doneWithNote', note: doneNote } : { kind: 'done' };`
        None => match done_note {
            Some(note) => Verdict::DoneWithNote(note),
            None => Verdict::Done,
        },
        // A tool that failed under the conditions this machine calls ordinary is not given up on after one try: another
        //  installer can hold the worktree's `node_modules` at this instant, and pnpm answers that with `File exists` rather
        //  than by waiting. The record keeps its claim, and its own count of tries bounds the retries (`MAX_TRIES`).
        //  The words are the tool's own and name no command: the notice a given-up record leaves quotes them beside the
        //  commands the record asked for (`package_repair_relink_notice.rs`), and a sentence spliced from here would be the
        //  wrapper's own remedy in the middle of the tool's answer.
        Some(first_failure) => Verdict::Retry(first_failure.clone()),
    };
}

/// What:
///  The environment the tools run in:
/// the service's own bounds and workers,
/// with the search path the add recorded when it recorded one.
/// Why:
///   The bounds are the service's own and are not the add's to set,
/// while the search path is the person's:
/// it decides which pnpm and which toolchain program run,
/// and their own children read it too.
/// The three answers a record can carry stay three here:
/// a record written before this release carried one keeps the service's path,
/// an add that held no path searches nowhere rather than searching the service's,
/// and the path the add resolved on is restored whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environmentAsTheAddLeftIt = (entry, environment) => entry.searchPath.kind === 'not-recorded' ? environment : { ...environment, searchPath: entry.searchPath.path ?? undefined };
/// ```
fn environment_as_the_add_left_it(
    entry: &RelinkEntry,
    environment: &RepairEnvironment,
) -> RepairEnvironment {
    return match entry.search_path {
        SearchPathOfTheAdd::NotRecorded => environment.clone(),
        // No path at all, so `find_program` finds nothing and a tool with its own link in the worktree uses that one.
        SearchPathOfTheAdd::Unset => RepairEnvironment {
            search_path: None,
            ..environment.clone()
        },
        SearchPathOfTheAdd::Set(ref search_path) => RepairEnvironment {
            search_path: Some(search_path.clone()),
            ..environment.clone()
        },
    };
}

/// The job's controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_relink_job_tests.rs"]
mod tests;
