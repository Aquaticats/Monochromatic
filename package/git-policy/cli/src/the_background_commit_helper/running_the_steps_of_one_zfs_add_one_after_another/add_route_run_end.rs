//! What:
//!  The end of one add:
//!  the repair of the new worktree beside the origin snapshot unmount when one is pending,
//!  the hand-over of its trash to the service,
//!  and the record's last phase.
//! Why:
//!  A filled worktree is whole before either runs,
//!  so neither fails the add:
//!  a trash the service cannot take stays named by its record,
//!  and a repair
//!  that finds nothing reports nothing
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  A12).
//!  The unmount request is formed before the repair thread starts,
//!  so a missing proof still stops the add before any repair writes,
//!  and the add waits for both the unmount and the repair before it answers.
//!  `add_route_run.rs` would go over the file-size limit carrying the end beside the runner,
//!  and the end is the one step that must not change the add's answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! finishTheAdd(steps, trash, unmountPending, record); // unmount beside repair, hand over, mark filled
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_mount::{
    PreparedOriginSnapshotUnmount,
    UnmountAskEnd,
    ask_the_prepared_unmount,
    prepare_origin_snapshot_unmount,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_receipts::origin_snapshot_mount_path;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
    write_the_record,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_state_of_one_zfs_clone_slot::{
    AfterTheMount,
    after_the_mount,
    the_object_the_path_shows,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::run_beside_caller;
use std::ffi::OsString;
use std::io::Write as _;
use std::path::Path;

/// What:
///  Repair the new worktree of this add after its trash was recorded.
/// Why:
///  `repair_and_hand_over` asks a named type rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RepairTheAddsWorktree { constructor(readonly steps: Steps) {} repair() { repairTheWorktree(this.steps); } }
/// ```
struct RepairTheAddsWorktree<'steps, 'route> {
    steps: &'steps Steps<'route>,
}

impl crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::TheRepairAfterHandOver for RepairTheAddsWorktree<'_, '_> {
    fn repair(self) {
        let steps = self.steps;
        #[cfg(target_os = "linux")]
        let _repair: TheAddsRepair = repair_the_worktree(steps);
    }
}

/// What:
///  The facts the package repair reads,
///  which a scoped thread can carry.
/// Why:
///  `Steps` holds a `RefCell` and cannot cross threads;
///  these borrowed fields are all `repair_the_worktree_of` reads.
#[derive(Clone, Copy)]
struct RepairFacts<'a> {
    /// The repository's Git context.
    context: &'a GitContext,
    /// The new worktree's slot path.
    destination: &'a Path,
    /// The main checkout's root.
    source_root: &'a Path,
    /// The person's arguments.
    arguments: &'a [OsString],
}

impl<'a> RepairFacts<'a> {
    /// Read the repair's facts from one add's steps.
    fn of_steps(steps: &'a Steps<'_>) -> RepairFacts<'a> {
        return RepairFacts {
            context: steps.context,
            destination: steps.route.destination.as_path(),
            source_root: steps.route.source_root.as_path(),
            arguments: steps.arguments,
        };
    }
}

/// What:
///  The repair the scoped thread runs beside the origin snapshot unmount.
/// Why:
///  `repair_and_hand_over` asks a named type,
///  and the thread may read only `RepairFacts`.
struct TheRepairBesideTheUnmount<'a> {
    facts: RepairFacts<'a>,
}

impl crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::TheRepairAfterHandOver for TheRepairBesideTheUnmount<'_> {
    fn repair(self) {
        #[cfg(target_os = "linux")]
        let _repair: TheAddsRepair = repair_the_worktree_of(self.facts);
    }
}

/// What:
///  One repair job carried to the scoped thread.
/// Why:
///  The thread takes one state value:
///  the repair facts and the trash the hand-over reads.
struct RepairBesideTheUnmount<'a> {
    facts: RepairFacts<'a>,
    trash: Option<&'a PendingTrash>,
}

/// Run the package repair and trash hand-over on the scoped thread.
fn repair_beside_the_unmount(state: RepairBesideTheUnmount<'_>) -> Result<(), String> {
    let mut notices = std::io::stderr();
    return crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::repair_and_hand_over(
        state.facts.context,
        state.trash,
        &mut notices,
        TheRepairBesideTheUnmount {
            facts: state.facts,
        },
    );
}

/// What:
///  The unmount job the calling thread runs beside the repair.
/// Why:
///  It carries the device and the request prepared before the repair thread started.
struct UnmountBesideTheRepair<'a> {
    device: &'a OpenedDevice,
    prepared: &'a PreparedOriginSnapshotUnmount,
}

/// Ask the helper for the prepared unmount on the calling thread.
fn ask_the_unmount_beside_the_repair(state: UnmountBesideTheRepair<'_>) -> UnmountAskEnd {
    return ask_the_prepared_unmount(state.device, state.prepared);
}

/// What:
///  Form the unmount request on the calling thread,
///  then run the repair on a scoped thread beside the unmount.
/// Why:
///  The request's proofs are read before the repair thread starts,
///  so a refusal still stops the add before any repair writes;
///  the caller asks the unmount while the thread repairs,
///  and the scope joins both before the answer.
fn run_the_unmount_beside_the_repair(
    steps: &Steps<'_>,
    trash: Option<&PendingTrash>,
    record: &BindingRecord,
) -> Result<(std::thread::Result<Result<(), String>>, UnmountAskEnd), StepRefusal> {
    let prepared: PreparedOriginSnapshotUnmount =
        prepare_origin_snapshot_unmount(steps.route.source_root.as_path(), record)?;
    let facts: RepairFacts<'_> = RepairFacts::of_steps(steps);
    return Ok(run_beside_caller(
        (
            RepairBesideTheUnmount {
                facts,
                trash,
            },
            repair_beside_the_unmount,
        ),
        (
            UnmountBesideTheRepair {
                device: steps.device,
                prepared: &prepared,
            },
            ask_the_unmount_beside_the_repair,
        ),
    ));
}

/// Repair the new worktree and hand its trash over;
/// neither fails the add.
pub(super) fn finish_the_add(
    steps: &Steps<'_>,
    trash: Option<PendingTrash>,
    unmount_pending: bool,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    let repair_result: Result<(), String>;
    if unmount_pending && origin_snapshot_mount_path(record.nonce.as_str()).is_dir() {
        let entered: bool = begin_step("zfsOriginSnapshotUnmount");
        let settled: Result<(std::thread::Result<Result<(), String>>, UnmountAskEnd), StepRefusal> =
            run_the_unmount_beside_the_repair(steps, trash.as_ref(), record);
        end_step(entered);
        let (repair_end, unmount_end): (std::thread::Result<Result<(), String>>, UnmountAskEnd) =
            settled?;
        repair_result = match repair_end {
            Ok(result) => result,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        if let UnmountAskEnd::Left(mut line) = unmount_end {
            if !line.ends_with('\n') {
                line.push('\n');
            }
            steps.out.borrow_mut().push(line);
        }
    } else {
        let mut notices = std::io::stderr();
        repair_result = crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::repair_and_hand_over(
            steps.context,
            trash.as_ref(),
            &mut notices,
            RepairTheAddsWorktree { steps },
        );
    }
    if let Err(reason) = repair_result {
        let _written: std::io::Result<()> =
            writeln!(std::io::stderr(), "monochromatic-git-policy-cli: {reason}");
    }
    // What:
    //  The line `making_and_mounting_a_worktree_clone/the_state_of_one_zfs_clone_slot/` answers for this add's slot,
    //  written once,
    //  and nothing at all when the slot still names the directory the record
    //  holds.
    // Why:
    //  The fill leaves the clone mounted over the slot,
    //  so a watch an editor or Git's fsmonitor daemon set on the folder Git
    //  registered there sees none of the clone's writes,
    //  and naming those watches is the wrapper's whole part of the repair
    //  (`SPEC.md`,
    //  "The clone route's repair and its watches, reached by the add's end").
    //  The answer is a line and never a refusal,
    //  so the add's status and its records are exactly what they were without
    //  it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = theLineAboutTheWatches(slot, record.slotIdentity); if (said) writeToStderr(said);
    // ```
    let said: Option<String> =
        the_line_about_the_watches(steps.route.destination.as_path(), record.slot_identity);
    if let Some(line) = said {
        let _written: std::io::Result<()> = std::io::stderr().write_all(line.as_bytes());
    }
    record.phase = Phase::Filled;
    return write_the_record(steps, record);
}

/// What:
///  The line the add's end says about the watches a clone's mount left blind,
///  or nothing when the slot still names the directory the record holds.
/// Why:
///  The two objects are the values the comparison reads,
///  so nothing here decides what a watch sees:
///  `making_and_mounting_a_worktree_clone/the_state_of_one_zfs_clone_slot/` answers that,
///  with the sentence it owns.
///  A slot that cannot be read and a record that holds no identity are each
///  said in one line instead of being passed off as a slot nothing moved,
///  and neither changes the add.
pub(super) fn the_line_about_the_watches(
    slot: &Path,
    recorded: Option<FolderIdentity>,
) -> Option<String> {
    let Some(recorded_identity) = recorded else {
        return Some(the_unjudged_line(
            slot,
            "the add's record holds no directory identity for the slot",
        ));
    };
    // What: the object the slot's path names now, which the comparison reads again for its own answer, ...
    // Why:  the record holds no device, so the device the recorded object is read beside is the slot's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = theObjectThePathShows(slot);
    // ```
    let now: ObjectId = match the_object_the_path_shows(slot) {
        Ok(found) => found,
        Err(error) => return Some(the_slot_could_not_be_read_line(slot, &error)),
    };
    // What: the object the record holds, read beside the object the path names now, ...
    // Why:  `slotIdentity=` carries the inode and the birth time and never the device, because the kernel's device is
    //       anonymous and belongs to one mount (`binding_encoding.rs`, F16), so the device the comparison reads is the
    //       slot's own and the two objects are told apart by inode and birth time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = { device: now.device, inode: recorded.inode, birth: recorded.birth };
    // ```
    let before: ObjectId = ObjectId {
        device: now.device,
        inode: recorded_identity.inode(),
        birth: recorded_identity.birth(),
    };
    // What: the comparison's own answer for the two objects, which carries the sentence only when the slot moved, ...
    // Why:  the sentence is the comparison's, so nothing here writes or decides one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compared = afterTheMount(slot, before);
    // ```
    let compared: std::io::Result<AfterTheMount> = after_the_mount(slot, before);
    return match compared {
        Ok(after) => after.line,
        Err(error) => Some(the_slot_could_not_be_read_line(slot, &error)),
    };
}

/// What:
///  What the package-manager repair of one worktree came to.
/// Why:
///  The last line of a fallback add says what still comes:
///  queued service work,
///  a step the person must run,
///  or nothing.
pub(crate) struct TheAddsRepair {
    /// The repair left work queued for the commit service.
    pub(crate) queued: bool,
    /// The repair left a step that still needs running,
    /// named on stderr.
    pub(crate) needs_a_step: bool,
}

/// Queue the same package repairs as an ordinary add while the ZFS timing record is active.
#[cfg(target_os = "linux")]
pub(crate) fn repair_the_worktree(steps: &Steps<'_>) -> TheAddsRepair {
    return repair_the_worktree_of(RepairFacts::of_steps(steps));
}

/// Queue the package repairs of one worktree from the four facts a scoped thread may carry.
#[cfg(target_os = "linux")]
fn repair_the_worktree_of(facts: RepairFacts<'_>) -> TheAddsRepair {
    // The environment this add hands its repair: the request carries it, and no file of the repair reads the
    // process's directory or names a ceiling.
    let environment: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job::the_environment_of_this_process();
    // What: the person's switches, read before Git is asked for the repair's manifests.
    // Why:  a `--no-checkout` add's repair returns before it reads either fact, so this add lists no manifest for it
    //       and starts no process nothing reads an answer from.
    let switch: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch::from_arguments(facts.arguments);
    // The manifests are listed with Git here, before the repair is called, so no file of the repair runs Git
    //  (`doc/planning/cli-git-source-layout-target-tree.md`, "The repair is given the manifest folders"), and only
    //  where the repair will read them. The common directory is the ask below, which starts no process until a
    //  reader of the repair reads it, so an ordinary add whose repair reads none pays no Git process at all.
    let manifest_directories: Option<Result<Vec<std::path::PathBuf>, String>> = if switch
        .no_checkout
    {
        None
    } else {
        Some(
            crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::manifest_directories(
                facts.context,
                facts.destination,
            ),
        )
    };
    // What: the one ask the repair makes for the repository's common Git directory,
    //       written here because this folder is where the Git call belongs and the repair runs none.
    // Why:  the Git context and the path are copied into the closure, so the wait it makes borrows nothing of this frame.
    let the_git = facts.context.clone();
    let the_destination: std::path::PathBuf = facts.destination.to_path_buf();
    let common_directory_ask = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::boxed_common_directory_ask(move || {
        let git = the_git.clone();
        let destination: std::path::PathBuf = the_destination.clone();
        return Box::pin(async move {
            return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::common_directory_awaiting(
                &git,
                destination.as_path(),
            )
            .await;
        })
            as std::pin::Pin<
                Box<
                    dyn std::future::Future<Output = Result<std::path::PathBuf, String>> + Send,
                >,
            >;
    });
    let common_directory: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::CommonDirectoryAskedAtMostOnce =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::CommonDirectoryAskedAtMostOnce::of(common_directory_ask);
    let request = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairRequest {
        manifest_directories: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::lent_manifest_directories(
            &manifest_directories,
        ),
        common_directory: &common_directory,
        git_program: facts.context.real_git.as_path(),
        source: facts.source_root,
        destination: facts.destination,
        switch,
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut findings = std::io::stderr();
    // Package repair reports worker durations separately from elapsed time.
    // Record them while the ZFS add still owns its timing record.
    // What: the program's own part of the repair, which the commit service's hand-over and the notice of a given-up
    //       relink are asked of.
    // Why:  one repair has one program's part, and the library names no file of the program.
    let the_program: std::sync::Arc<
        dyn monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
    > = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_hand_over::the_repair_served_by_this_program();
    let did = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair::repair_copied_folder(
        &request,
        &mut findings,
        &the_program,
    );
    let queued: bool = did.findings.iter().any(|finding| {
        return matches!(
            &finding.outcome,
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Outcome::Queued { .. }
        );
    });
    let needs_a_step: bool = did.findings.iter().any(|finding| {
        return matches!(
            &finding.outcome,
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Outcome::Failed { .. }
        );
    });
    crate::the_background_commit_helper::running_one_command_and_cleaning_up_the_worktree_it_made::worktree_copy_after_lock::note_the_steps_the_repair_measured(
        did,
    );
    return TheAddsRepair {
        queued,
        needs_a_step,
    };
}

/// What:
///  The one line for a slot whose own path could not be read,
///  whichever of the two reads refused it.
/// Why:
///  A person reads one sentence for one state,
///  and the second read repeats the first's possibility.
fn the_slot_could_not_be_read_line(
    slot: &Path,
    error: &std::io::Error,
) -> String {
    return the_unjudged_line(
        slot,
        format!("the slot's own path cannot be read ({error})").as_str(),
    );
}

/// What:
///  The one line that says a comparison of the watches could not be made,
///  with the slot it is about and the read that failed.
/// Why:
///  Silence would read as "the watches still see the tree",
///  which is the one answer the wrapper cannot give when it compared nothing,
///  and the line says the add is unaffected so nobody treats it as a failure.
fn the_unjudged_line(
    slot: &Path,
    reason: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: whether the watches on {} still see the clone cannot be said, because {reason}; the add's answer and its records are unchanged, and a file watch an editor or `git fsmonitor--daemon` set on the slot before the mount may see no write in the new tree, so reopen the folder in the editor if one was set there.\n",
        slot.display()
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_route_run_end_tests.rs"]
mod tests;
