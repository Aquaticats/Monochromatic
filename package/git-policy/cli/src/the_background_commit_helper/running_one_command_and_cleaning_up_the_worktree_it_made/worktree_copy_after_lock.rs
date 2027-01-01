//! What:
//!  What is left to do once the ignored state of a new worktree is in place:
//! hand the trash a snapshot left there to the commit service,
//! and repair the package-manager state.
//! Why:
//!  A copy or a snapshot keeps links exactly as the source had them,
//! so each tool's own offline repair makes them work at the new location;
//! and the trash of the leave-out is the service's work,
//! not the add's:
//! the add writes the record and returns,
//! so the person never waits for hundreds of thousands of deletions
//!  (`doc/planning/cli-git-worktree-add-cost-of-its-trash.md`).
//! Neither step can fail the add:
//! a repair that cannot finish names the command to run,
//! and a trash the service could not be told about is named with the record that still empties it later.
//! The code sits in a file of its own so `worktree_copy.rs` stays under the line limit,
//! and that file re-exports what its caller needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! repairAndHandOver(after.trash, () => repairCreated(after));
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::shared_notice_stream::SharedNoticeStream;
#[cfg(all(test, target_os = "linux"))]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::WhatTheRepairDid;
#[cfg(target_os = "linux")]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::the_commands_a_repair_prints::MANUAL_COMMAND;
#[cfg(target_os = "linux")]
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::SearchPathOfTheAdd;
#[cfg(target_os = "linux")]
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::Invocation;
use std::io::Write;
use std::path::PathBuf;

/// What:
///  What is left to do once the ignored state is in place:
/// the source the ignored files came from,
/// the worktrees the command created,
/// and the trash a snapshot left.
/// Why:
///   The package-manager repairs touch only the new worktrees and read the source,
/// so no other add has to wait for them;
/// they run last,
/// with the facts the copy found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AfterLock = { sourceRoot?: string; created: string[]; trash?: PendingTrash };
/// ```
pub(crate) struct AfterLock {
    /// The checkout the ignored files came from;
    /// none for a bare repository,
    /// which copies nothing.
    pub(crate) source_root: Option<PathBuf>,
    /// The repository's common Git directory,
    /// where the service's queue lives.
    pub(crate) common_dir: PathBuf,
    /// The roots of every worktree the command created,
    /// a snapshot's included;
    /// empty after a failed copy.
    pub(crate) created: Vec<PathBuf>,
    /// The trash a snapshot left in the worktree it carried,
    /// which the commit service empties after the command returns.
    #[cfg(target_os = "linux")]
    pub(crate) trash: Option<PendingTrash>,
}

/// What:
///  Repair the package-manager state of every worktree the command created,
/// once its ignored state is in place.
/// Why:
///   A copy or a snapshot keeps links and build state exactly as the source had them;
/// each tool's own offline repair makes them work at the new location (`package_repair.rs`).
/// It never fails the add:
/// a repair that cannot finish says so in one line that names the command to run.
/// A bare repository has no source worktree,
/// so nothing was copied and nothing is repaired.
///  It runs on the worktree the registration binding confirmed,
/// and no lock stands around it,
/// so a slow tool never holds another add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const root of roots) repairWorktree({ git, source, destination: root, switch, environment }, stderr);
/// ```
#[cfg(target_os = "linux")]
fn repair_created(
    invocation: &Invocation,
    after: &AfterLock,
    stderr: &mut dyn Write,
) {
    if invocation.repair.no_checkout {
        return;
    }
    let Some(source_root) = after.source_root.as_ref() else {
        return;
    };
    let environment: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job::the_environment_of_this_process();
    let search_path: SearchPathOfTheAdd = match environment.search_path.as_ref() {
        None => SearchPathOfTheAdd::Unset,
        Some(path) => SearchPathOfTheAdd::Set(path.clone()),
    };
    for root in &after.created {
        match crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink::hand_over_install_to_the_service(
            invocation.context.real_git.as_path(),
            after.common_dir.as_path(),
            root.as_path(),
            source_root.as_path(),
            search_path.clone(),
            &environment.start_directory,
        ) {
            Ok(record) => {
                if !invocation.quiet {
                    let _written = writeln!(
                        stderr,
                        "monochromatic-git-policy-cli: the package-manager state of {} has work queued: chromapm install will make it right after this command returns; its record {} shows its progress in {}/{{pending,claimed,done,failed}}.",
                        root.display(),
                        record.id,
                        record.work_dir.display()
                    );
                }
            }
            Err(reason) => {
                let _written = writeln!(
                    stderr,
                    "monochromatic-git-policy-cli: the worktree {} still needs one step (the package state was not handed to chromapm: {reason}); run {MANUAL_COMMAND}.",
                    root.display()
                );
            }
        }
    }
}

/// What:
///  Write every step the repair measured into this add's timing record.
/// Why:
///   The repair measures its own steps and this program keeps the record,
/// so the durations arrive here and the record holds the names it always did
/// (`doc/planning/cli-git-source-layout-target-tree.md`,
/// "The repair reports its step times").
/// The repair's findings are the ones it already printed,
/// so only its steps are read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTheStepsTheRepairMeasured(did: WhatTheRepairDid) { for (const [name, spent] of did.steps) addTiming.noteWork(name, spent); }
/// ```
#[cfg(all(test, target_os = "linux"))]
pub(crate) fn note_the_steps_the_repair_measured(did: WhatTheRepairDid) {
    for (name, spent) in did.steps {
        // What: `name.as_str()` lends the owned `String` as the `&str` the recorder takes.
        // Why:  the record copies the name it is given, so this frame keeps ownership of nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // addTiming.noteWork(name, spent);
        // ```
        crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::note_work(name.as_str(), spent);
    }
}

/// What:
///  Record any snapshot cleanup and request package repairs before waking the service for it.
/// Why:
///  The service can prioritize a relink it already sees.
///  Both operations share the command's notice stream and neither failure changes the add's result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repairAndHandOver(after.trash, () => repairCreated(after));
/// ```
#[cfg(target_os = "linux")]
pub(crate) fn finish_trash_and_repair(
    invocation: &Invocation,
    after: &AfterLock,
    stderr: &mut (dyn Write + Send),
) {
    let stream: crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::shared_notice_stream::NoticeStream<'_> =
        std::sync::Mutex::new(stderr);
    let mut notices = SharedNoticeStream {
        held: &stream,
        quiet: false,
    };
    let mut findings = SharedNoticeStream {
        held: &stream,
        quiet: false,
    };
    if let Err(reason) = crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::repair_and_hand_over(
        &invocation.context,
        after.trash.as_ref(),
        &mut notices,
        RepairCreatedAfterLock {
            invocation,
            after,
            findings: &mut findings,
        },
    ) {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
            "worktreeCopyAfterLock",
            format!("monochromatic-git-policy-cli: {reason}").as_str(),
        );
    }
}

/// What:
///  Repair the worktree with the invocation and findings this command holds.
/// Why:
///  `repair_and_hand_over` asks a named type rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RepairCreatedAfterLock { repair() { repairCreated(this.invocation, this.after, this.findings); } }
/// ```
struct RepairCreatedAfterLock<'invocation, 'after, 'findings> {
    invocation: &'invocation Invocation,
    after: &'after AfterLock,
    findings: &'findings mut dyn Write,
}

impl crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::TheRepairAfterHandOver for RepairCreatedAfterLock<'_, '_, '_> {
    fn repair(self) {
        repair_created(self.invocation, self.after, self.findings);
    }
}

/// What:
///  The same two steps where no target of this build has a trash or a package repair.
/// Why:
///   The caller of this file is the same on every platform,
/// so the shape of the call is too,
/// and the work that this build cannot do is nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finishTrashAndRepair = (invocation, after, stderr) => {};
/// ```
#[cfg(not(target_os = "linux"))]
pub(crate) fn finish_trash_and_repair(
    _invocation: &Invocation,
    _after: &AfterLock,
    _stderr: &mut (dyn Write + Send),
) {
    return;
}

/// Trash-and-repair controls stay out of the release executable.
#[cfg(all(test, target_os = "linux"))]
#[path = "worktree_copy_after_lock_tests.rs"]
mod tests;

/// The control that the repair's measured steps reach the add's own timing record.
#[cfg(test)]
#[path = "a_repairs_steps_reach_the_adds_own_timing_record_tests.rs"]
mod a_repairs_steps_reach_the_adds_own_timing_record_tests;
