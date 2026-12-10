//! What:
//!  What is left to do once the ignored state of a new worktree is in place:
//! hand the trash a snapshot left there to
//!  the commit service,
//! and repair the package-manager state.
//! Why:
//!  A copy or a snapshot keeps links and build state exactly as the source had them,
//! so each tool's own offline
//!  repair makes them work at the new location;
//! and the trash of the leave-out is the service's work,
//! not the add's:
//! the add
//!  writes the record and returns,
//! so the person never waits for hundreds of thousands of deletions
//!  (`doc/planning/cli-git-worktree-add-cost-of-its-trash.md`).
//! Neither step can fail the add:
//! a repair that cannot finish
//!  names the command to run,
//! and a trash the service could not be told about is named with the record that still
//!  empties it later.
//! The code sits in a file of its own so `worktree_copy.rs` stays under the line limit,
//! and that file
//!  re-exports what its caller needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! handOverTrash(after.trash); repairCreated(after); // the trash's emptying is the service's
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::shared_notice_stream::SharedNoticeStream;
#[cfg(target_os = "linux")]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair::repair_copied_folder;
#[cfg(target_os = "linux")]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::WhatTheRepairDid;
#[cfg(target_os = "linux")]
#[cfg(target_os = "linux")]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::{
    RepairEnvironment,
    RepairRequest,
};
#[cfg(target_os = "linux")]
#[cfg(target_os = "linux")]
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::Invocation;
use std::io::Write;
use std::path::PathBuf;

/// What:
///  What is left to do once the ignored state is in place:
/// the source the ignored files came from,
/// the worktrees the
///  command created,
/// and the trash a snapshot left.
/// Why:
///   The package-manager repairs touch only the new worktrees and read the source,
/// so no other add has to wait for them;
/// they
///  run last,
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
/// each tool's own offline repair makes
///  them work at the new location (`package_repair.rs`).
/// It never fails the add:
/// a repair that cannot finish says so in one
///  line that names the command to run.
/// A bare repository has no source worktree,
/// so nothing was copied and nothing is repaired.
///  It runs on the worktree the registration binding confirmed,
/// and no lock stands around it,
/// so a slow tool never holds
///  another add.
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
    let Some(source) = after.source_root.as_deref() else {
        return;
    };
    // What: the environment this command hands every repair it starts.
    // Why:  one add repairs every worktree it created, and each is handed the one value, so the process's directory is
    //       read once per environment built here and no file of the repair reads it.
    let environment: RepairEnvironment =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job::the_environment_of_this_process();
    for root in &after.created {
        // What: the person's switches, read before Git is asked for the repair's manifests.
        // Why:  a `--no-checkout` add's repair returns before it reads either fact, so this add lists no manifest for it
        //       and starts no process nothing reads an answer from.
        let switch: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch = invocation.repair;
        // The manifests are listed with Git here, before the repair is called, so no file of the repair runs Git
        //  (`doc/planning/cli-git-source-layout-target-tree.md`, "The repair is given the manifest folders"), and only
        //  where the repair will read them. The common directory is the ask below, which starts no process until a
        //  reader of the repair reads it, so an ordinary add whose repair reads none pays no Git process at all.
        let manifest_directories: Option<Result<Vec<PathBuf>, String>> = if switch.no_checkout {
            None
        } else {
            Some(
                crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::manifest_directories(
                    &invocation.context,
                    root.as_path(),
                ),
            )
        };
        // What: the one ask the repair makes for the repository's common Git directory,
        //       written here because this folder is where the Git call belongs and the repair runs none.
        // Why:  the two facts are copied into the closure, so the wait it makes borrows nothing of this frame.
        let common_directory_ask = {
            let the_git = invocation.context.clone();
            let the_destination: PathBuf = root.clone();
            Box::new(move || {
                let git = the_git.clone();
                let destination: PathBuf = the_destination.clone();
                return Box::pin(async move {
                    return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::common_directory_awaiting(
                        &git,
                        destination.as_path(),
                    )
                    .await;
                })
                    as std::pin::Pin<
                        Box<dyn std::future::Future<Output = Result<PathBuf, String>> + Send>,
                    >;
            })
        };
        let common_directory: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::CommonDirectoryAskedAtMostOnce =
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::CommonDirectoryAskedAtMostOnce::of(common_directory_ask);
        let request: RepairRequest<'_> = RepairRequest {
            manifest_directories: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::lent_manifest_directories(
                &manifest_directories,
            ),
            common_directory: &common_directory,
            git_program: invocation.context.real_git.as_path(),
            source,
            destination: root.as_path(),
            switch,
            environment: &environment,
            exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
            encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
        };
        // What: the program's own part of the repair, which the commit service's hand-over and the notice of a given-up
        //       relink are asked of.
        // Why:  one repair has one program's part, and the library names no file of the program.
        let the_program: std::sync::Arc<
            dyn monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
        > = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_hand_over::the_repair_served_by_this_program();
        note_the_steps_the_repair_measured(repair_copied_folder(&request, stderr, &the_program));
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
#[cfg(target_os = "linux")]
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
///  Hand the trash a snapshot left to the commit service,
/// then repair the package-manager state of every worktree the command
///  created.
/// Why:
///   The two are one after the other because neither waits for the other:
/// the hand-over is a record and a wake,
///  and the emptying it asks for runs in the service after this command has returned.
/// The repair's lines go to the
///  stream the command was given through its one lock,
/// as before,
/// and the hand-over's single line goes beside it.
/// A hand-over
///  that cannot reach the service is reported and never fails the add:
/// its record still names the trash,
/// so the
///  service empties it when it next runs for the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOver(after.trash); repairCreated(after);
/// ```
#[cfg(target_os = "linux")]
pub(crate) fn finish_trash_and_repair(
    invocation: &Invocation,
    after: &AfterLock,
    stderr: &mut (dyn Write + Send),
) {
    let stream: crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::shared_notice_stream::NoticeStream<'_> =
        std::sync::Mutex::new(stderr);
    if let Some(pending) = after.trash.as_ref() {
        // The hand-over is a step of its own: a record and a wake, timed beside the repair so the record of the add says what
        //  the service was told and how long that took.
        let hand_over_entered: bool =
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step("handOverTrash");
        let mut notices = SharedNoticeStream {
            held: &stream,
            quiet: false,
        };
        let told: Result<(), String> =
            crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::hand_over_to_the_service(
                &invocation.context,
                pending,
                &mut notices,
            );
        crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::end_step(hand_over_entered);
        if let Err(reason) = told {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                "worktreeCopyAfterLock",
                format!("monochromatic-git-policy-cli: {reason}").as_str(),
            );
        }
    }
    let mut findings = SharedNoticeStream {
        held: &stream,
        quiet: false,
    };
    repair_created(invocation, after, &mut findings);
}

/// What:
///  The same two steps where no target of this build has a trash or a package repair.
/// Why:
///   The caller of this file is the same on every platform,
/// so the shape of the call is too,
/// and the work that this build cannot do is
///  nothing.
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
