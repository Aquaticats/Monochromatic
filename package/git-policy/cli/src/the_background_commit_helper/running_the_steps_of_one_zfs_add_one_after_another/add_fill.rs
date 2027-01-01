//! What:
//!  The fill:
//!  the frozen proof for a capture read from the live checkout,
//!  the proof's phase marker,
//!  the clone's leave-outs,
//!  the private index,
//!  the restore,
//!  the pointer's exchange,
//!  and the check of the result,
//!  in the order the design writes them.
//! Why:
//!  The clone already occupies the destination during the fill.
//!  Until the pointer exchange its Git directory is a copy and must not receive Git commands.
//!  The verified restore precedes the exchange
//!  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
//!  "The restore":
//!  steps 2 to 8).
//!  Step 10's clean source wrote nothing through Git,
//!  so the private index was the captured index normalized and published.
//!  Step 11 adds the restore:
//!  the private index is the index the btrfs rung's own `restore_dirty` reads and writes,
//!  so the clone is reset to the commit the caller asked for and the
//!  paths Git must write go through Git's own conversion.
//!  A resume after any kill reads the states those writes leave:
//!  the marker says the proof phase passed,
//!  an existing trash is the leave-out's own,
//!  the private name's absence with the real name present says the publication ran,
//!  and the pointer file with the trash's manifest says the exchange happened.
//!  What the fill reads is `add_fill_input_and_result.rs`'s,
//!  the restore is `add_fill_restore.rs`'s,
//!  the leave-out is `add_fill_leave_outs.rs`'s,
//!  and the check is `add_fill_check.rs`'s,
//!  so this file is the one order those steps hold.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const trash = fillTheClone({ source, plan, cloneRoot, capture, pointer, admin });
//! ```

use super::add_route_report::end_step_with;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_chromapm_question::{
    package_leave_outs_from_index,
    package_leave_outs_from_index_in_thread,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_leaves_out::PackageLeaveOuts;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    marker_is_ours,
    publish_marker,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange::exchange_the_git_entry;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_check::check_the_result;
use super::add_fill_leave_outs::{
    ProofBeside,
    clone_questions,
    leave_out_the_clone_with,
    prove_clone_beside,
    the_existing_trash,
};
use super::add_fill_restore::{
    restore_the_clone_asking,
    the_restore_still_runs,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_dirty_restore_stage_git_questions::StageQuestions;
use super::add_proof_origin_records::publish_left_out_changes;
use super::add_proof_tree::{
    copied_git_before_fill,
    record_fill_change,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
    FillTreeProof,
    read_fill_tree_proof,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::{
    index_for_the_fill,
    pending_stands,
    publish_the_private_index,
    published_stands,
    write_the_private_index,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::entry_metadata_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange_preparation::{
    PreparedExchange,
    prepare_the_exchange,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::Filled;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_receipts::origin_snapshot_mount_path;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::run_beside_caller;
use std::ffi::OsStr;
use std::sync::Arc;

/// What:
///  Prove the mounted clone,
///  leave out what must not be carried,
///  publish the index,
///  exchange the pointer,
///  and check the result.
/// Why:
///  Each step reads the state a kill at the step before it leaves,
///  so a resume continues instead of repeating a write.
///
/// # Errors
/// The proof refused,
/// a leave-out refused,
/// the index could not be written or published,
/// the exchange refused,
/// or the result is not the worktree the record names.
/// What:
///  Why the fill stopped,
///  and whether the frozen proof was what refused the clone.
/// Why:
///  Only a proof refusal settles the attempt and tries a new record and snapshot;
///  every other refusal keeps today's answer and records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FillRefusal = { message: string; proof: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct FillRefusal {
    /// The sentence a person reads for the refusal.
    pub(crate) message: String,
    /// Whether the frozen proof refused the clone.
    pub(crate) proof: bool,
}

impl From<String> for FillRefusal {
    /// A refusal that is not the proof's.
    fn from(message: String) -> FillRefusal {
        return FillRefusal {
            message,
            proof: false,
        };
    }
}

/// What:
///  Fill the mounted clone and tell a proof refusal from any other.
/// Why:
///  The add route retries only what the frozen proof refused;
///  all other fill errors keep their message and their records.
///
/// # Errors
/// The proof refused,
/// a leave-out refused,
/// the index could not be written or published,
/// the exchange refused,
/// or the result is not the worktree the record names.
pub(crate) fn fill_the_clone_telling_a_proof_refusal(
    input: &FillInput<'_>
) -> Result<Filled, FillRefusal> {
    let root: std::fs::File = match open_root(input.clone_root) {
        Ok(root) => root,
        Err(error) => {
            return Err(FillRefusal::from(format!(
                "the clone root {} cannot be opened without a link ({error})",
                input.clone_root.display()
            )));
        }
    };
    let already_exchanged: bool = match entry_metadata_at(&root, OsStr::new(".git")) {
        Ok(found) => found.is_file(),
        Err(_) => false,
    };
    // A repeated add whose restore and pointer preparation already ran must
    // only finish the exchange. The preparation itself changed the old digest.
    let proved = !already_exchanged && marker_is_ours(input.home, input.slot, input.nonce)?;
    let only_exchange = already_exchanged
        || (proved
            && super::unfinished_add_finish::exchange_was_prepared(
                input.clone_root,
                input.admin_path,
            ));
    // What: a clone cut from the origin snapshot holds that snapshot's blocks, so its tracked walk
    //  only repeats the capture the add read from the same snapshot.
    //  The fill's writer set-aside and restore checks still notice what another session writes into the clone.
    // Why: the proof walk is a whole-checkout wait with nothing to catch in snapshot order;
    //  an add whose older root half captured from the live checkout keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const captureIsTheSnapshot = capture.source.equals(originSnapshotMountPath(nonce));
    // if (!alreadyExchanged && !proved) {
    //   if (!captureIsTheSnapshot) await proveTheCloneBesideLeaveOuts();
    //   stops.after('proof');
    //   await publishMarker();
    // }
    // ```
    let capture_is_the_snapshot: bool = input.capture.source.as_slice()
        == origin_snapshot_mount_path(input.nonce.as_str())
            .as_os_str()
            .as_encoded_bytes();
    let mut leave_outs_beside_proof: Option<Arc<PackageLeaveOuts>> = None;
    if !already_exchanged && !proved {
        if !capture_is_the_snapshot {
            let (leave_outs_joined, proof_outcome) = run_beside_caller(
                (
                    (
                        input.clone_root.to_path_buf(),
                        input.source.clean.index_bytes.clone(),
                        input.source.clean.hash_length,
                    ),
                    package_leave_outs_from_index_in_thread,
                ),
                (
                    ProofBeside {
                        capture: input.capture,
                        clone_root: input.clone_root,
                    },
                    prove_clone_beside,
                ),
            );
            end_step_with(
                begin_step("zfsProof"),
                match proof_outcome {
                    Ok(()) => Ok(()),
                    Err(message) => Err(FillRefusal {
                        message,
                        proof: true,
                    }),
                },
            )?;
            leave_outs_beside_proof = Some(match leave_outs_joined {
                Ok(found) => found,
                Err(payload) => std::panic::resume_unwind(payload),
            });
        }
        input.stops.after("proof");
        let home: std::fs::File = match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(input.home) {
            Ok(home) => home,
            Err(error) => {
                return Err(FillRefusal::from(format!(
                    "the record home {} cannot be opened ({error})",
                    input.home.display()
                )));
            }
        };
        if let Err(error) = publish_marker(&home, input.slot, input.nonce) {
            return Err(FillRefusal::from(format!(
                "the proof's marker cannot be published ({error})"
            )));
        }
    }
    input
        .stops
        .hold("marker-published")
        .map_err(FillRefusal::from)?;
    let fresh_proof: bool = matches!(
        read_fill_tree_proof(input.home, input.slot, input.nonce)?,
        Some(FillTreeProof::OriginSnapshot(_))
    );
    // Read the original Git evidence once, before changing the working tree.
    // After the exchange there is no copied Git directory at this path.
    let original_git: Option<String> = if only_exchange || fresh_proof {
        None
    } else {
        Some(copied_git_before_fill(
            input.home,
            input.slot,
            input.nonce,
            input.clone_root,
        )?)
    };
    let mut questions_before: Option<StageQuestions> = None;
    let mut manifest: Option<TrashManifest> = if only_exchange {
        the_existing_trash(input.clone_root)?
    } else {
        let package_leave_outs: Arc<PackageLeaveOuts> = match leave_outs_beside_proof {
            Some(found) => found,
            None => package_leave_outs_from_index(
                input.clone_root,
                input.source.clean.index_bytes.as_slice(),
                input.source.clean.hash_length,
            ),
        };
        if input.clone_root.join(".git/index").is_file() {
            match clone_questions(input) {
                Ok(found) => questions_before = Some(found),
                Err(error) => {
                    debug(
                        "addFill",
                        format!(
                            "the clone's questions were not asked before the leave-out ({error})"
                        )
                        .as_str(),
                    );
                }
            }
        }
        let left_out: Option<TrashManifest> = end_step_with(
            begin_step("zfsLeaveOuts"),
            leave_out_the_clone_with(input, package_leave_outs, questions_before.as_ref()),
        )?;
        if fresh_proof {
            publish_left_out_changes(
                input.home,
                input.slot,
                input.nonce,
                input.clone_root,
                left_out.as_ref(),
            )?;
        } else if let Some(administration) = original_git.as_deref() {
            record_fill_change(
                input.home,
                input.slot,
                input.nonce,
                input.clone_root,
                administration,
            )?;
        }
        input.stops.hold("leave-outs").map_err(FillRefusal::from)?;
        input.stops.after("leave-outs");
        left_out
    };
    if !only_exchange && !published_stands(input.admin_path) && !pending_stands(input.admin_path) {
        // The seed is the clone's copied index, which D1 just proved equal to the
        // capture: a fresh read of the source's index could hold a later write.
        let copied_index: std::path::PathBuf = input.clone_root.join(".git").join("index");
        // What: the bound the copied index may be read to, from its own length beside the capture's recorded one.
        // Why:  a fill whose proof was waived for a held clone reads an index the capture did not prove, which may be longer than the capture recorded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bound = Math.max(capture.index.size, statSync(copiedIndex).size) + 1;
        // ```
        let copied_length: u64 = match std::fs::metadata(copied_index.as_path()) {
            Ok(found) => found.len(),
            Err(_) => 0,
        };
        let seed_bound: u64 = input
            .capture
            .index
            .size
            .max(copied_length)
            .saturating_add(1);
        let seed: Vec<u8> = match read_regular_file(copied_index.as_path(), seed_bound) {
            Ok(seed) => seed,
            Err(refusal) => {
                return Err(FillRefusal::from(format!(
                    "the clone's copied index cannot be read for the fill ({refusal:?}); Ways forward: run the add again at the same slot, which resumes this add, or make the worktree with Git's own checkout"
                )));
            }
        };
        let bytes: Vec<u8> = end_step_with(
            begin_step("zfsPrivateIndex"),
            index_for_the_fill(seed.as_slice(), input.hash_length),
        )?;
        // A killed Git leaves its waiting index and its lock behind, and the write
        // below refuses a name that stands: the wrapper's own step clears both.
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_interrupted_add_settlement::clear_the_waiting_index(
            input.admin_path,
        );
        let admin: std::fs::File = match open_root(input.admin_path) {
            Ok(admin) => admin,
            Err(error) => {
                return Err(FillRefusal::from(format!(
                    "the registration {} cannot be opened ({error})",
                    input.admin_path.display()
                )));
            }
        };
        write_the_private_index(&admin, bytes.as_slice())?;
        input.stops.after("index");
    }
    if !only_exchange
        && the_restore_still_runs(input.admin_path, input.clone_root, already_exchanged)
    {
        manifest = restore_the_clone_asking(input, fresh_proof, manifest, questions_before)?;
        if !fresh_proof && let Some(administration) = original_git.as_deref() {
            record_fill_change(
                input.home,
                input.slot,
                input.nonce,
                input.clone_root,
                administration,
            )?;
        }
        input.stops.after("restore");
    }
    let prepared: PreparedExchange = end_step_with(
        begin_step("zfsExchange"),
        prepare_the_exchange(input.clone_root, input.pointer, manifest),
    )?;
    input.stops.after("trash-entry");
    input.stops.hold("trash-entry").map_err(FillRefusal::from)?;
    let admin: std::fs::File = match open_root(input.admin_path) {
        Ok(admin) => admin,
        Err(error) => {
            return Err(FillRefusal::from(format!(
                "the registration {} cannot be opened ({error})",
                input.admin_path.display()
            )));
        }
    };
    if !published_stands(input.admin_path) {
        publish_the_private_index(&admin, input.admin_path)?;
    }
    input.stops.after("publish");
    exchange_the_git_entry(input.clone_root, &prepared)?;
    input.stops.after("exchange");
    input.stops.hold("exchange").map_err(FillRefusal::from)?;
    check_the_result(input)?;
    // The filled worktree is no resumable state, so the proof's records go in
    // the design's order: the marker first, then the capture. A kill between
    // them leaves a capture whose nonce the next add clears.
    crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture(input.home, input.slot);
    crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_kept_path::remove_kept_path(input.home, input.slot);
    input.stops.after("capture-removed");
    return Ok(Filled {
        trash: Some(PendingTrash {
            destination: input.clone_root.to_path_buf(),
            common_dir: input.common_dir.to_path_buf(),
            manifest: prepared.manifest,
            taken_over: 0,
            quiet: input.quiet,
        }),
    });
}

/// What:
///  Fill the mounted clone and report a refusal as its sentence.
/// Why:
///  The existing callers and controls read one string;
///  the route that retries a proof refusal reads the same fill through the telling function above.
///
/// # Errors
/// The proof refused,
/// a leave-out refused,
/// the index could not be written or published,
/// the exchange refused,
/// or the result is not the worktree the record names.
pub fn fill_the_clone(input: &FillInput<'_>) -> Result<Filled, String> {
    return match fill_the_clone_telling_a_proof_refusal(input) {
        Ok(filled) => Ok(filled),
        Err(refusal) => Err(refusal.message),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_fill_tests.rs"]
mod tests;
