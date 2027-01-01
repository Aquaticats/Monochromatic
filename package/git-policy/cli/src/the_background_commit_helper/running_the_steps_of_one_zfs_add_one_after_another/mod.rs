//! Runs one ZFS clone add one step after another:
//! the entry point that gates,
//! preflights,
//! claims and continues a resume,
//! the steps that write each phase of the record,
//! the fill that proves the clone,
//! sets aside what the new worktree must not keep,
//! restores it to the commit the caller asked for and checks the result,
//! and the end that repairs the new worktree and hands its trash over.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `add_route_report.rs`:
//!   time the phases and report only the route that answers.
//! - `add_proof_tree_entry.rs` encodes a mounted entry for both proof formats.
//! - `add_proof_tree.rs`:
//!   the digest of a mounted copy's tree,
//!   and the refusal that keeps a tree holding what the add did not write.
//! - `add_proof_origin_records.rs`:
//!   the left-out change record of one fill.
//! - `add_proof_origin_restore_records.rs`:
//!   the restore change record of one fill.
//! - `add_proof_clean_removes_record.rs`:
//!   the record of what the fill's clean removes.
//! - `add_proof_compare_clone_record.rs`:
//!   the recovery's compare-clone record and the private slot it names.
//! - `add_proof_compare_clone_seams.rs`:
//!   the kill points a control stops the compare clone's cleanup at.
//! - `add_proof_compare_clone_plan.rs`:
//!   the destruction plan a compare clone carries before its unmount request.
//! - `add_proof_origin_tree_walk.rs`:
//!   walking both trees for the fresh-copy comparison.
//! - `add_proof_unanswered.rs`:
//!   the record that a tree proof got no answer from the root handler,
//!   and the shortcut that keeps the tree at once from it.
//! - `add_proof_kept_path.rs`:
//!   the one path that kept a tree and the shortcut that keeps it again.
//! - `add_proof_unmounted_clone.rs`:
//!   proving an unmounted clone through pool written space and a mount.
//! - `add_proof_writes_after_the_comparison.rs`:
//!   watching every folder of the clone for a change after the comparison and before its unmount.
//! - `add_proof_watching_every_folder.rs`:
//!   the walk on several threads that arms those watches and reads every entry's change time.
//! - `add_proof_keep_tree_after_a_late_write.rs`:
//!   keeping the tree mounted again when the watch finds a change,
//!   and naming the path or the reason.
//! - `add_fill_post_restore_check.rs`:
//!   every path the restore wrote,
//!   compared with the entry Git recorded for it.
//! - `add_fill_large_files_settings_that_leave_them_alone.rs`:
//!   whether the new worktree's settings let Git LFS write a large file's whole content.
//! - `add_fill_large_files_the_clone_already_holds.rs`:
//!   the large files the conversion write leaves alone because the clone holds them as Git would write them.
//! - `add_fill_conversion_write.rs`:
//!   the paths a `.gitattributes` rule reaches,
//!   written through Git's own conversion.
//! - `add_fill_keep_the_writers_move.rs`:
//!   moves one path into a new trash entry,
//!   passing a path that is gone over.
//! - `add_fill_keep_the_writers_walk.rs`:
//!   the walk of a listed folder that holds an ignored path,
//!   taking its other files as paths of their own.
//! - `add_fill_keep_the_writers_commit.rs`:
//!   the files of the commit the add checks out,
//!   and whether one path equals the file recorded there.
//! - `add_fill_keep_the_writers_files.rs`:
//!   the paths written into the mounted clone,
//!   set aside in the trash by one rename before the restore,
//!   skipping the files the restore wrote as the commit's own.
//! - `add_fill_restore_clone_changes.rs`:
//!   whether the clone changed since its earlier questions were asked.
//! - `add_fill_restore.rs`:
//!   whether the restore still runs,
//!   the reset of the clone,
//!   and the two steps after it.
//! - `add_fill_leave_outs.rs`:
//!   the leave-out's trash and the record of what it holds.
//! - `unfinished_add_finish.rs`:
//!   finishing the exchange of an unfinished add whose restore already ran.
//! - `add_fill.rs`:
//!   the order the fill's steps hold:
//!   the proof,
//!   the marker,
//!   the index,
//!   the exchange and the end.
//! - `add_proof_mount_request_back.rs`:
//!   reading,
//!   cancelling and putting back the clone's durable mount request.
//! - `add_proof_unmount.rs`:
//!   unmounting the clone an add recorded through the handler and its receipt.
//! - `add_ask_the_commit_service.rs`:
//!   one queue record and one wake that ask the commit service to take up what an add leaves for it.
//! - `add_proof_origin_trash_folder.rs`:
//!   letting the add's own trash folders pass the fresh-copy comparison when the record names them.
//! - `add_proof_origin_folder_entries.rs`:
//!   finding folders of a walked tree and what lies below them without searching the whole tree.
//! - `add_proof_origin_compare_restore.rs`:
//!   checking a restore record's absent and written paths against the walked trees.
//! - `add_proof_origin_compare_entries.rs`:
//!   judging two walked trees against the add's records and naming the path that kept the tree.
//! - `add_proof_origin_changes.rs`:
//!   walking a mounted clone and a fresh copy of its origin snapshot and handing them to the comparison.
//! - `add_proof_recovery_slot_cleanup.rs`:
//!   removing the recovery slot folder after a served unmount.
//! - `add_proof_compare_clone_unmount.rs`:
//!   unmounting a compare clone through the handler with its plan already standing.
//! - `add_proof_compare_clone_cleanup_operations.rs`:
//!   the operations a compare-clone cleanup makes,
//!   as a seam a control answers.
//! - `add_proof_compare_clone_cleanup.rs`:
//!   removing the compare clone and clearing its plan,
//!   claim,
//!   slot and record.
//! - `add_proof_compare_clone_removal_cleanup.rs`:
//!   the cleanup one whole removal asks for,
//!   over the same compare-clone cleanup.
//! - `add_proof_fresh_clone_cleanup.rs`:
//!   setting up the private recovery slot.
//! - `add_proof_fresh_clone_cleanup_outcome.rs`:
//!   clearing what a comparison left before the kept-tree shortcut and naming both answers.
//! - `add_proof_shared_by_the_settle_and_the_comparison.rs`:
//!   writing a clone's pages out and the name of the timing note about a comparison.
//! - `add_proof_fresh_clone.rs`:
//!   proving only the add's own changes touched the clone.
//! - `unfinished_add_rollback_tree.rs`:
//!   the tree proof a retry or rollback makes before it may destroy the clone.
//! - `unfinished_add_rollback_checks.rs`:
//!   the identity and tree proofs a retry or rollback makes under the slot's claim.
//! - `add_proof_left_over_comparison_clone.rs`:
//!   handing a second clone that will not go to the service,
//!   and removing what was handed over.
//! - `add_proof_objects.rs`:
//!   destroying the clone and origin snapshot an add itself recorded.
//! - `add_proof_change_times_since_made.rs`:
//!   whether any entry of a mounted clone changed since it was made.
//! - `add_proof_questions_about_a_clones_objects.rs`:
//!   the two questions about a clone's rewritten objects.
//! - `add_proof_asking_the_pool_which_objects_changed.rs`:
//!   the requests that answer them from the pool.
//! - `add_proof_no_object_changed_since_it_was_made.rs`:
//!   judging those objects against the clone's making.
//! - `add_proof_shown_untouched.rs`:
//!   showing a mounted clone untouched by the pool or by the walk,
//!   before and after its unmount.
//! - `add_proof_untouched_clone.rs`:
//!   telling a copy nobody wrote into from its written space and change times since it was made.
//! - `add_proof_gone_clone.rs`:
//!   whether a clone whose worktree is gone needs no proof of its tree.
//! - `add_route_steps_waiting.rs`:
//!   waiting for the clone's mount and recording the verified mount.
//! - `add_route_steps.rs`:
//!   one step per phase,
//!   each reading what a kill left.
//! - `add_route_run_end.rs`:
//!   the end of one add,
//!   repairing the new worktree and handing its trash over.
//! - `a_slot_that_already_has_a_root_record.rs`:
//!   exclude a fresh clone that the recorded identities would prevent mounting.
//! - `add_proof_retry.rs`:
//!   the proof attempt bound,
//!   the settle marker and the retry's lines.
//! - `add_proof_who_holds_the_copy.rs`:
//!   naming the processes that keep an add's copy.
//! - `add_proof_set_the_refused_clone_aside.rs`:
//!   setting a refused clone aside for the commit service instead of looking through it while a person waits.
//! - `add_proof_kept_clone.rs`:
//!   finishing the worktree from the clone another mount namespace held,
//!   using Git's own checkout in place.
//! - `add_proof_fallback_safe_checkout.rs`:
//!   finishing an interrupted checkout without overwriting the files already standing in the slot.
//! - `add_proof_fallback_finish.rs`:
//!   the finishing work after Git's own checkout filled the kept slot:
//!   copying the ignored files and repairing the package state,
//!   the sentence about the worktree,
//!   and removing the add's records.
//! - `add_proof_fallback_checkout.rs`:
//!   the fallback's checkout half:
//!   releasing the lock and running Git's own checkout in the kept slot.
//! - `add_proof_fallback.rs`:
//!   the fallback that releases the lock,
//!   runs Git's own checkout and removes the add's records.
//! - `add_proof_settle_attempt_records.rs`:
//!   the records one proof retry settle clears and the new names it gives the add.
//! - `add_proof_settle.rs`:
//!   settling this attempt's clone and snapshot for a retry or Git's own checkout.
//! - `add_proof_attempts.rs`:
//!   the snapshot,
//!   clone,
//!   mount and fill loop with its bounded proof retry.
//! - `add_route_claim.rs`:
//!   the slot's single-owner claim.
//! - `add_route_run_chosen_route.rs`:
//!   the route one add runs with its gathered facts,
//!   and the managed-lock check the route makes.
//! - `add_route_run_start.rs`:
//!   the checks before the route runs and the reason the ordinary path takes the add.
//! - `add_route_run.rs`:
//!   the entry point,
//!   the claim and the phase machine.
//! - `clearing_the_registration_and_underlay_an_unfinished_add_leaves.rs`:
//!   removing the pointer and registration when the registration directory is gone,
//!   and the empty underlay folder whose identity the record holds.
//! - `unfinished_add_rollback.rs`:
//!   rolling an unfinished add back:
//!   unmount,
//!   destroy,
//!   clear and remove records.
//! - `unfinished_add_recovery_result.rs`:
//!   the two endings of a settle and the one line each prints.
//! - `unfinished_add_recovery_slots.rs`:
//!   finding the slots whose records a command meets and naming one by two spellings.
//! - `unfinished_add_recovery_refusals.rs`:
//!   the two refusals of a command that would work in a folder settling an add can take away.
//! - `unfinished_add_settling_one_slot.rs`:
//!   settling the unfinished add of one slot under that slot's claim.
//! - `confirming_the_mount_of_a_command_above_an_unmounted_clone.rs`:
//!   the two independent mount readings and the seam trait a command above an unmounted clone asks.
//! - `the_mount_request_and_seams_of_a_command_above_an_unmounted_clone.rs`:
//!   the live seams a command in the folder of an unmounted clone asks.
//! - `the_wait_and_lines_of_a_command_above_an_unmounted_clone.rs`:
//!   the wait loop,
//!   refusal lines and mounted-folder entry of that command.
//! - `refusing_a_command_above_an_unmounted_clone.rs`:
//!   asking for the mount back before a command runs in the bare folder of an unmounted clone.
//! - `refusing_a_command_in_the_folder_of_an_unfinished_add.rs`:
//!   ending a command typed in the folder of an add that is still at work or did not finish.
//! - `unfinished_add_notices.rs`:
//!   what a command elsewhere says about an unfinished add instead of trying to settle it,
//!   and the one request of the commit service.
//! - `unfinished_add_recovery.rs`:
//!   the scan a wrapper command runs before Git when it meets an unfinished add.
//! - `sweeping_the_cut_off_adds_with_nothing_left_record_folder.rs`:
//!   the file names one add leaves in the record folder,
//!   and the slots that folder names for a sweep.
//! - `sweeping_the_cut_off_adds_with_nothing_left_pool.rs`:
//!   the two questions the sweep asks the pool before a cut-off add's records may go,
//!   and the release's answer through the kernel's ZFS device.
//! - `sweeping_the_cut_off_adds_with_nothing_left.rs`:
//!   what sweeps the records of cut-off adds whose clone,
//!   snapshot,
//!   registration,
//!   mount and folder are gone,
//!   or whose slot holds only an empty folder it removes with `rmdir`.
//! - `unfinished_add_attempts.rs`:
//!   the commit service's one try to settle each unfinished add.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finished = runAZfsAdd(realGit, args, overlay, facts); // null: the ordinary add
//! ```

/// The fill's order.
pub mod add_fill;

/// The leave-out's trash and its record.
pub mod add_fill_leave_outs;

/// The settings under which Git LFS writes a large file's whole content.
mod add_fill_large_files_settings_that_leave_them_alone;

/// The large files the conversion write leaves alone.
mod add_fill_large_files_the_clone_already_holds;

/// The fill's conversion write.
pub mod add_fill_conversion_write;

/// The fill's check of the paths the restore wrote.
pub mod add_fill_post_restore_check;

/// Whether the clone changed since its earlier questions were asked.
pub(crate) mod add_fill_restore_clone_changes;

/// Whether the restore still runs,
/// the reset itself,
/// and the two steps after it.
pub mod add_fill_restore;

pub(crate) mod add_fill_keep_the_writers_move;

pub(crate) mod add_fill_keep_the_writers_walk;

pub(crate) mod add_fill_keep_the_writers_commit;

pub(crate) mod add_fill_keep_the_writers_files;

/// A fresh add at a previously recorded slot can still use an ordinary checkout.
pub mod a_slot_that_already_has_a_root_record;

/// The byte order of a mounted file's rollback evidence.
mod add_proof_tree_entry;

/// The digest of a mounted copy's tree and the refusal that keeps an outsiders' tree.
pub(crate) mod add_proof_tree;

/// The records of the fill's changes.
pub(crate) mod add_proof_origin_records;

/// The restore change record of one fill.
pub(crate) mod add_proof_origin_restore_records;

/// The record of what the fill's clean removes.
pub(crate) mod add_proof_clean_removes_record;

/// The recovery's compare-clone record.
pub(crate) mod add_proof_compare_clone_record;

/// The kill points a control stops the compare clone's cleanup at.
pub(crate) mod add_proof_compare_clone_seams;

/// The destruction plan a compare clone carries before its unmount request.
pub(crate) mod add_proof_compare_clone_plan;

/// Unmounting a compare clone through the handler with its plan already standing.
pub(crate) mod add_proof_compare_clone_unmount;

/// The operations a compare-clone cleanup makes,
/// as a seam a control answers.
pub(crate) mod add_proof_compare_clone_cleanup_operations;

/// Removing the compare clone and clearing its plan,
/// claim,
/// slot and record.
pub(crate) mod add_proof_compare_clone_cleanup;

/// The cleanup one whole removal asks for,
/// over the same compare-clone cleanup.
pub(crate) mod add_proof_compare_clone_removal_cleanup;

/// Walking both trees for the fresh-copy comparison.
pub(crate) mod add_proof_origin_tree_walk;

/// The record that a tree proof got no answer from the root handler.
pub(crate) mod add_proof_unanswered;

/// The one path that kept a tree.
pub(crate) mod add_proof_kept_path;

/// Proving an unmounted clone before its rollback.
pub(crate) mod add_proof_unmounted_clone;

/// Watching for a clone changed after the comparison and before its unmount.
pub(crate) mod add_proof_writes_after_the_comparison;

/// Keeping a clone changed after the comparison and before its unmount,
/// mounted again with its kept-tree sentence.
pub(crate) mod add_proof_keep_tree_after_a_late_write;

/// The walk that watches every folder of a clone and reads every entry's change time.
mod add_proof_watching_every_folder;

/// What the settle of an untouched clone and the comparison of the trees both use.
pub(crate) mod add_proof_shared_by_the_settle_and_the_comparison;

/// Whether any entry of a mounted clone changed since it was made.
pub(crate) mod add_proof_change_times_since_made;

/// The two questions about a clone's rewritten objects.
pub(crate) mod add_proof_questions_about_a_clones_objects;

/// The requests that answer them from the pool.
pub(crate) mod add_proof_asking_the_pool_which_objects_changed;

/// Judging the rewritten objects of a clone against the time it was made.
pub(crate) mod add_proof_no_object_changed_since_it_was_made;

/// Showing a mounted clone untouched by the pool or by the walk,
/// before and after its unmount.
pub(crate) mod add_proof_shown_untouched;

/// Handing a second clone that will not go to the service,
/// and removing what was handed over.
pub(crate) mod add_proof_left_over_comparison_clone;

/// Telling a copy nobody wrote into by the written space and the change times since it was made.
pub(crate) mod add_proof_untouched_clone;

/// Whether a clone whose worktree is gone needs no proof of its tree.
pub(crate) mod add_proof_gone_clone;

/// Letting the add's own trash folders pass the fresh-copy comparison.
pub(crate) mod add_proof_origin_trash_folder;

/// Finding folders of a walked tree and what lies below them without searching the whole tree.
pub(crate) mod add_proof_origin_folder_entries;

/// Checking a restore record's absent and written paths against the walked trees.
pub(crate) mod add_proof_origin_compare_restore;

/// Judging two walked trees against the add's records.
pub(crate) mod add_proof_origin_compare_entries;

/// Walking a mounted clone and a fresh copy of its origin snapshot.
pub(crate) mod add_proof_origin_changes;

/// Removing the recovery slot folder after a served unmount.
pub(crate) mod add_proof_recovery_slot_cleanup;

/// Setting up and removing the recovery's new clone.
pub(crate) mod add_proof_fresh_clone_cleanup;

/// Clearing what a comparison left before the kept-tree shortcut and naming both answers.
pub(crate) mod add_proof_fresh_clone_cleanup_outcome;

/// Proving only the add's own changes touched the clone.
pub(crate) mod add_proof_fresh_clone;

/// Reading,
/// cancelling and putting back the clone's durable mount request.
pub(crate) mod add_proof_mount_request_back;

/// Unmounting the clone an add recorded through the handler and its receipt.
pub(crate) mod add_proof_unmount;

/// Destroying the clone and snapshot an add itself recorded.
pub(crate) mod add_proof_objects;

/// The proof attempt bound,
/// the settle marker and the retry's lines.
pub(crate) mod add_proof_retry;

/// Asking the commit service to take up what an add leaves for it.
pub(crate) mod add_ask_the_commit_service;

/// Naming the processes that keep an add's copy.
pub(crate) mod add_proof_who_holds_the_copy;

/// Setting a refused clone aside for the commit service.
mod add_proof_set_the_refused_clone_aside;

/// Finishing the worktree from the clone another mount namespace held.
pub(crate) mod add_proof_kept_clone;

/// Finishing an interrupted checkout without overwriting the files already standing in the slot.
pub(crate) mod add_proof_fallback_safe_checkout;

/// The finishing work after Git's own checkout filled the kept slot:
/// copying the ignored files and repairing the package state,
/// the sentence about the worktree,
/// and removing the add's records.
pub(crate) mod add_proof_fallback_finish;

/// The fallback's checkout half:
/// releasing the lock and running Git's own checkout in the kept slot.
pub(crate) mod add_proof_fallback_checkout;

/// The fallback that releases the lock and finishes with Git's own checkout.
pub(crate) mod add_proof_fallback;

/// The records one proof retry settle clears and the new names it gives the add.
pub(crate) mod add_proof_settle_attempt_records;

/// Settling a refused clone and snapshot for a retry or Git's own checkout.
pub(crate) mod add_proof_settle;

/// The snapshot,
/// clone,
/// mount and fill loop with its bounded proof retry.
pub(crate) mod add_proof_attempts;

/// The progress and result of a route that can hand the add back to Git.
mod add_route_report;

/// The slot's single-owner claim.
pub(crate) mod add_route_claim;

/// The route one add runs with its gathered facts,
/// and the managed-lock check the route makes.
pub mod add_route_run_chosen_route;

/// The route's entry point and runner.
pub(super) mod add_route_run_start;

/// The entry point and path of one ZFS add.
pub mod add_route_run;

/// Finishing the exchange of an unfinished add whose restore already ran.
/// What a command in the folder of an unfilled slot is told.
mod refusing_a_command_in_the_folder_of_an_unfinished_add;

/// Asking for the mount back before a command runs in the bare folder of an unmounted clone.
mod confirming_the_mount_of_a_command_above_an_unmounted_clone;

mod the_mount_request_and_seams_of_a_command_above_an_unmounted_clone;

mod the_wait_and_lines_of_a_command_above_an_unmounted_clone;

mod refusing_a_command_above_an_unmounted_clone;

mod unfinished_add_finish;

/// Removing the pointer and registration when the registration directory is gone,
/// and removing the empty underlay folder whose identity the record holds.
mod clearing_the_registration_and_underlay_an_unfinished_add_leaves;

/// The tree proof the unfinished-add rollback makes before it may destroy the clone.
mod unfinished_add_rollback_tree;

/// The identity and tree proofs the unfinished-add rollback makes.
mod unfinished_add_rollback_checks;

/// Rolling an unfinished add back:
/// unmount,
/// destroy,
/// clear and remove records.
mod unfinished_add_rollback;

/// The two endings of a settle and the one line each prints.
mod unfinished_add_recovery_result;

/// Finding the slots whose records a command meets and naming one by two spellings.
mod unfinished_add_recovery_slots;

/// The two refusals of a command that would work in a folder settling an add can take away.
mod unfinished_add_recovery_refusals;

/// Settling the unfinished add of one slot under that slot's claim.
mod unfinished_add_settling_one_slot;

/// The scan a wrapper command runs before Git when it meets an unfinished add.
pub(crate) mod unfinished_add_recovery;

/// What a command elsewhere says about an unfinished add instead of trying to settle it.
mod unfinished_add_notices;

/// The commit service's one try to settle each unfinished add.
pub(crate) mod unfinished_add_attempts;

/// The file names one add leaves in the record folder,
/// and the slots that folder names for a sweep.
pub(crate) mod sweeping_the_cut_off_adds_with_nothing_left_record_folder;

/// The two questions the sweep asks the pool before a cut-off add's records may go,
/// and the release's answer through the kernel's ZFS device.
pub(crate) mod sweeping_the_cut_off_adds_with_nothing_left_pool;

/// Removing the records of a cut-off add that left nothing behind.
pub(crate) mod sweeping_the_cut_off_adds_with_nothing_left;

/// The end of one add,
/// after the fill.
pub mod add_route_run_end;

/// Waiting for the clone's mount and recording the verified mount.
pub mod add_route_steps_waiting;

pub mod add_route_steps;

pub use add_fill::fill_the_clone;

pub use add_route_run::{
    FILLED_NOTE,
    run_a_zfs_add,
};
