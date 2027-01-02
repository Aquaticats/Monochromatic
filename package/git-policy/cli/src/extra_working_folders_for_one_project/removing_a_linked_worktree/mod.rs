//! Removes a linked worktree that is a subvolume and rescues its unshown notices.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `origin_refusal.rs`:
//!   the refusal's name,
//!   re-exported from the file that holds it.
//! - `origin_refusal_answers_named_object.rs`:
//!   the clone and the slot a refusal names.
//! - `origin_refusal_answers_receipt_words.rs`:
//!   the cause's own name and the step word a record files it under.
//! - `origin_refusal_causes.rs`:
//!   the part of a message that names the cause,
//!   its object,
//!   its field and the mark's two counts.
//! - `origin_refusal_words.rs`:
//!   the three forms of message and the ways forward.
//! - `origin_refusal_answers.rs`:
//!   each cause's message form,
//!   the record rule that follows,
//!   and the sentence a person reads.
//! - `worktree_removal_a_worktree_inside_keeps_the_outer_one.rs`:
//!   whether another worktree this repository registers stands inside the one a removal names,
//!   the reading that finds those registrations,
//!   and the two sentences a person reads when one does.
//! - `worktree_removal_around_begun.rs`:
//!   the record a removal writes before its pass empties a worktree around a volume,
//!   so a command killed in that pass leaves a state the same command finishes.
//! - `worktree_removal_clears_the_pool.rs`:
//!   the removal of the shadow pool a removed worktree's commits were served from,
//!   taken after the removal proved the worktree is gone.
//! - `worktree_removal_held_commits_words.rs`:
//!   the words a person reads about a held commit,
//!   and the paragraph that stops a removal and names the command that finishes it.
//! - `worktree_removal_held_commits_keeping.rs`:
//!   keeping one held commit a record names on a reference of the common Git directory,
//!   at the batch's own kept name or beside a name another commit holds.
//! - `worktree_removal_held_commits_unreadable_record.rs`:
//!   the commit behind a held record this build cannot read,
//!   read from its batch's own reference and kept the same way,
//!   or the refusal that keeps the worktree.
//! - `worktree_removal_held_commits.rs`:
//!   what becomes of the commit a reference lock holds in a linked worktree that Git removes:
//!   the service of every linked worktree and the answer the sweep reads.
//! - `worktree_removal_interrupted_destroy.rs`:
//!   the finish of a removal whose destroy happened and whose registration did not go.
//! - `worktree_removal_leaving_that_outlives_its_record.rs`:
//!   the record of one subvolume a removal renamed aside,
//!   written before the rename and settled by nothing,
//!   and the queueing of its delete that outlives the queue record's own state.
//! - `worktree_removal_leaves_a_subvolume_for_the_service.rs`:
//!   the subvolumes this program leaves for the commit service to delete,
//!   moved out of a tree that is being removed with one rename and a record.
//! - `worktree_removal_clears_the_ahead_pool.rs`:
//!   the snapshots this program made ahead of an add,
//!   taken out of a worktree's administrative directory before that worktree is removed.
//! - `worktree_removal_deletions_for_service_work.rs`:
//!   the deletion-record fingerprint tied to one service work item,
//!   so only a retry of that work skips unchanged entries.
//! - `worktree_removal_deletions.rs`:
//!   the entries a removal takes from a worktree,
//!   named in the repository's log before anything of them goes.
//! - `worktree_removal_only_deletions.rs`:
//!   whether everything Git reports about a worktree is an entry missing from it,
//!   which is the state a removal that was killed in the middle leaves.
//! - `worktree_removal_goes_around_a_foreign_volume_reports.rs`:
//!   the words a removal that went around a volume prints,
//!   and the line a later add adds to Git's own refusal.
//! - `worktree_removal_goes_around_a_foreign_volume_records.rs`:
//!   the record such a removal leaves,
//!   and the words a later command shows for it once.
//! - `worktree_removal_snapshot_promotion.rs`:
//!   what a removal snapshot kept,
//!   promoted to the notices every worktree shows.
//! - `worktree_removal_rescue_removal_state.rs`:
//!   whether the worktree a removal snapshot was taken for is gone,
//!   refused,
//!   or still on its way,
//!   judged from the Git directory,
//!   the processes that took the snapshot and the checkout.
//! - `worktree_removal_rescue.rs`:
//!   what becomes of the unshown push notices and unfinished pushes of a linked worktree that Git removes.
//! - `worktree_removal_rescue_forgetting_a_finished_push.rs`:
//!   the removal of one push's saved record from the snapshot of its removed worktree,
//!   and of the snapshot itself once it holds nothing else.
//! - `worktree_removal_the_entries_gits_own_expiry_keeps.rs`:
//!   the two readings of `git reflog expire --dry-run`'s answer:
//!   the answer Git gave for the entries this program read,
//!   and whether that answer is about exactly those entries.
//! - `worktree_removal_what_a_record_holds.rs`:
//!   the bound one record of a worktree is read under,
//!   the words a refused read is said in,
//!   the shape an object name has,
//!   the read of one record that may not be there,
//!   and the object names one record's text holds.
//! - `worktree_removal_detached_head.rs`:
//!   the commit a worktree's `HEAD` names,
//!   read from the record in a files repository and asked of Git where a reftable repository writes its placeholder.
//! - `worktree_removal_a_notes_merge_that_stopped.rs`:
//!   the records a `git notes merge` that stopped leaves in a worktree's own Git directory,
//!   and the sentence a person reads about the commit one of them names.
//! - `worktree_removal_the_lines_of_a_reflog.rs`:
//!   the lines of a reflog as Git reads them:
//!   the two object names one line holds,
//!   the message beside them,
//!   and whether a file below `logs` is a reflog at all.
//! - `worktree_removal_the_objects_a_fetch_head_names.rs`:
//!   a worktree's `FETCH_HEAD` bytes without the lines proven to come from a network remote,
//!   when a landed removal asks for that filter.
//! - `worktree_removal_the_names_that_die_with_the_worktree.rs`:
//!   the names a worktree's own Git directory holds that a removal deletes with it:
//!   the references Git keeps for one worktree,
//!   every object a log below `logs` names,
//!   and every object the records of an operation that stopped name.
//! - `worktree_removal_the_names_that_survive_it.rs`:
//!   the names that outlive a removal of a worktree:
//!   every reference outside the namespaces Git keeps per worktree,
//!   and every object a log under the repository's common Git directory names in an entry Git's own expiry keeps.
//! - `worktree_removal_the_sentence_a_person_reads.rs`:
//!   one object the worktree's own state names,
//!   and the sentence a person reads about it.
//! - `worktree_removal_what_no_surviving_name_reaches.rs`:
//!   the candidates no name that survives the removal reaches:
//!   what Git says each one is,
//!   the context a question carrying its input in a file needs,
//!   and the one walk that answers for all of them at once.
//! - `worktree_removal_keeps_git_work.rs`:
//!   the Git work a removal would leave named by nothing:
//!   an object only the worktree's own state names,
//!   and the worktrees whose state that removal takes with the one it names.
//! - `worktree_removal_hidden_edits_sentence.rs`:
//!   the sentence a person reads about one tracked file whose edit a mark hides.
//! - `worktree_removal_hidden_edits.rs`:
//!   the edits a tracked file holds under an `assume-unchanged` or `skip-worktree` mark,
//!   which keep the worktree a removal would otherwise take.
//! - `worktree_removal_cut_off_add_gate.rs`:
//!   whether a registered worktree is an add cut off before its index,
//!   and the guard that keeps it when only part of that state holds.
//! - `worktree_remove_hand_over_begun_record.rs`:
//!   the record that says a removal of one worktree began,
//!   so a command killed inside it is finished by the next one.
//! - `worktree_branch_tips_merged_into_a_destination.rs`:
//!   the current destination and exact tip for each queued landing.
//! - `worktree_landed_kept_retry_tip_reason.rs`:
//!   the optional tip-kept reason field of a kept-worktree retry record.
//! - `worktree_landed_kept_retry.rs`:
//!   the durable record of a landed worktree a sweep kept,
//!   which a later landed sweep examines again with the current guards.
//! - `worktree_landed_kept_retry_forgetting.rs`:
//!   forgetting one kept-worktree retry record only while it is the record a sweep read.
//! - `worktree_remove_hand_over_records_beside_the_registration.rs`:
//!   the records a removal writes beside a worktree's registration,
//!   which say which worktree a record was written for.
//! - `worktree_remove_hand_over_kept_notice_meaning.rs`:
//!   what a kept reason means without its changing parts.
//! - `worktree_remove_hand_over_kept_worktree_notice.rs`:
//!   the words a person reads for a worktree a removal kept.
//! - `worktree_remove_hand_over_service_git_and_pool.rs`:
//!   the Git a service's own removal starts,
//!   and the pool of the worktree it removes.
//! - `worktree_remove_hand_over_subvolume_delete.rs`:
//!   the kernel's destroy of the subvolume one record names.
//! - `worktree_remove_notices.rs`:
//!   the four lines a removal that destroyed a subvolume prints,
//!   and the one place that chooses between them.
//! - `worktree_remove_outcome.rs`:
//!   how one attempt to remove a worktree ended,
//!   and what each ending needs of the caller.
//! - `worktree_remove_process_report.rs`:
//!   the words of a removal refused because a process is working in the worktree.
//! - `worktree_removal_own_service_identity.rs`:
//!   the wrapper's own commit service in a worktree,
//!   its processes,
//!   and which of its queued jobs is at work there.
//! - `worktree_removal_own_service_work.rs`:
//!   the bounded wait for the wrapper's own commit service at work in the worktree,
//!   and the words a refusal adds when that work outlasts it.
//! - `worktree_remove_registry.rs`:
//!   which registration of the invoking repository a worktree directory belongs to,
//!   and whether Git would pick that same worktree for the name the person typed.
//! - `worktree_deletions_when_git_removes_a_registered_worktree.rs`:
//!   resolve the registration for a deletion Git performs.
//! - `worktree_removal_leftover_main_rules.rs`:
//!   main's files and ignore rules,
//!   read once and placed in a temporary work tree for Git's check-ignore.
//! - `worktree_removal_leftover_proofs.rs`:
//!   the small folder proving a folder is a leftover,
//!   and the commit of main and the entry its last look recorded.
//! - `worktree_removal_leftover_folder_entry.rs`:
//!   the entry kinds and the comparison of one entry with main.
//! - `worktree_removal_leftover_folder_files.rs`:
//!   the depth-first walk over a leftover folder and the comparison of its entries with main.
//! - `worktree_removal_leftover_folder_comparison.rs`:
//!   whether every file of a kept leftover folder is ignored by main's rules or equals main.
//! - `worktree_removal_leftover_notices.rs`:
//!   the notice that a leftover folder was removed,
//!   its record and its once-only reader.
//! - `worktree_removal_leftover_records.rs`:
//!   the durable proof and queue item of a leftover folder,
//!   and the exact queue names its request uses.
//! - `worktree_removal_leftover_requeue.rs`:
//!   the command's look at the proof folder,
//!   queueing a look only when main moved or the blocker changed or went.
//! - `worktree_removal_leftover_folder.rs`:
//!   the service's removal of a leftover folder when the comparison finds no reason to keep it.
//! - `worktree_removal_holds_the_worktree.rs`:
//!   the directories one removal holds open,
//!   the last look at them before the destroy,
//!   and the lock that keeps a worktree.
//! - `worktree_removal_the_checkout_of_a_branch.rs`:
//!   the checkouts that hold files,
//!   and which of them has one branch.
//! - `worktree_removal_the_checkout_a_landed_commit_is_compared_in.rs`:
//!   where a landed worktree's ignored files have to stand,
//!   and why that checkout.
//! - `worktree_removal_the_second_a_clones_origin_snapshot_was_taken.rs`:
//!   the second the add of a ZFS clone took its snapshot,
//!   which dates the ignored files of the clone.
//! - `worktree_removal_takes_its_pending_deletions.rs`:
//!   the subvolumes this program left inside a worktree for its commit service to delete,
//!   moved out of that tree before its removal hands anything to the kernel or to Git.
//! - `worktree_remove_hand_over_queue_and_wake_warning.rs`:
//!   the warning a removal prints when the service that reads its record was not told.
//! - `worktree_remove_hand_over_queue_and_wake.rs`:
//!   the record a removal queues for the commit service,
//!   and the wake that makes the service of the repository read it.
//! - `worktree_remove_hand_over_queue_and_wake_hand_over.rs`:
//!   the hand-over that writes and queues one worktree removal's record
//!   and wakes the service that reads it.
//! - `worktree_removal_held_worktrees.rs`:
//!   whether a worktree whose removal found its clone held still has a running holder,
//!   and the retry a command starts once every recorded holder is gone.
//! - `worktree_branch_reflog_tip_move.rs`:
//!   when one branch reflog first named a commit and the reflog line fields it reads.
//! - `worktree_branch_reflog_witness.rs`:
//!   the held-before parse of one witness reflog text.
//! - `worktree_branch_reflog.rs`:
//!   the commits a branch's own reflog says it was made from and moved between.
//! - `worktree_branch_which_was_made_from_which.rs`:
//!   whether a branch a merge brought in was brought to its own base,
//!   or whether the branch that moved only took its base's newer state.
//! - `worktree_branch_others_still_build_on.rs`:
//!   whether another branch still builds on a branch whose work landed.
//! - `worktree_landed_kept_retry_queued_landing.rs`:
//!   the landing record the commit service reads for a removal it was handed.
//! - `worktree_remove_hand_over_finished_removal.rs`:
//!   the finish of one service removal once its path proved the worktree gone.
//! - `worktree_remove_hand_over.rs`:
//!   the hand-over of a worktree's subvolume to the commit service,
//!   the removal the service makes around a volume that is not its own,
//!   and the names every caller already uses.
//! - `worktree_remove_plan.rs`:
//!   the plan of a `git worktree remove` that names one directory and no option.
//! - `worktree_remove_reports.rs`:
//!   the reports a removal can end with,
//!   one of them for a registration whose `modules` folder a command with no force may not empty.
//! - `worktree_removal_plain_folder_hand_over.rs`:
//!   the rename and records that hand an ordinary worktree's folder to the commit service.
//! - `worktree_removal_forgets_the_folder.rs`:
//!   the call that tells chromapm a removed worktree's folder is gone.
//! - `worktree_removal_a_folder_a_failed_removal_left.rs`:
//!   the folder a removal recorded in `failed` left standing while no registration serves it,
//!   and the one sentence the next command of the repository says about it.
//! - `worktree_removal_finishes_an_interrupted_destroy.rs`:
//!   the finish of a removal a command killed once its destroy happened,
//!   and the words for what a person still has to do.
//! - `worktree_removal_what_stood_when_it_was_allowed.rs`:
//!   the list of what stood in a folder when its removal was allowed,
//!   and the first entry that is newer.
//! - `worktree_removal_finishes_what_git_left.rs`:
//!   the finish of a removal Git carried out part way,
//!   from the record written before Git runs.
//! - `worktree_removal_finishes_a_removal_cut_short.rs`:
//!   the finish of a removal a kill cut short,
//!   queued by a command and made by the commit service.
//! - `worktree_removal_puts_back_the_pointer_git_deleted.rs`:
//!   the `.git` file the service's own killed removal deleted,
//!   written again so the removal can go on.
//! - `worktree_removal_goes_around_a_foreign_volume.rs`:
//!   the removal that goes around a subvolume or a mount point it did not make,
//!   and the words it says about what it left.
//! - `worktree_removal_an_untold_registration_a_pointer_below_names.rs`:
//!   the same question for a worktree whose registration names no folder,
//!   asked of the `.git` files below the one that is to go.
//! - `worktree_remove_request_and_last_look.rs`:
//!   what one removal is asked to do,
//!   and one question its caller answers while it runs.
//! - `worktree_remove_clears_the_registration.rs`:
//!   what a removal does after the subvolume is gone:
//!   the snapshots ahead of an add cleared out of the registration,
//!   the registration emptied through the descriptors the removal holds,
//!   and the words for what still stands when it cannot go.
//! - `worktree_removal_of_a_plain_worktree.rs`:
//!   the clean plain worktree removal record written before the first deletion,
//!   the removal that deletes its entries and finishes its registration,
//!   and the read and write of that record.
//! - `worktree_removal_of_a_plain_worktree_resume.rs`:
//!   the resume of a recorded plain removal and the finish of its registration when the folder is gone.
//! - `worktree_removal_of_a_plain_worktree_old.rs`:
//!   the words for an older half-removed plain worktree and the question that finds it.
//! - `worktree_removal_git_work_it_would_destroy.rs`:
//!   the one question a removal asks about the Git work its destroy would destroy,
//!   in the words a person reads,
//!   asked by every route at the moment it decides.
//! - `worktree_removal_second_look_ignored_files.rs`:
//!   which checkout the ignored files of a worktree are compared with,
//!   and the allowed or refused answer of that comparison.
//! - `worktree_removal_second_look.rs`:
//!   the proof that a removal may go,
//!   made again immediately before the destruction.
//! - `worktree_removal_leaving_queueing.rs`:
//!   queueing one leaving's delete again,
//!   for a renamed subvolume and for a renamed plain folder.
//! - `worktree_removal_plain_folder_for_the_service.rs`:
//!   the service's deletion of that renamed folder with the held-parent walk.
//! - `worktree_removal_leavings_a_command_queues_again.rs`:
//!   the look every command makes at those records:
//!   the delete of a leaving no queue record owes is queued again,
//!   and a place this program may not act on is named for the person.
//! - `worktree_removal_the_folder_a_removal_left.rs`:
//!   the last look a removal takes at the name it removed,
//!   the folder a writer of this program puts back there,
//!   and the words for a folder that stays.
//! - `worktree_removal_cut_off_add_folder.rs`:
//!   the removal of the folder of a worktree whose add was cut off before its index,
//!   file by file through the descriptors the removal holds.
//! - `worktree_remove_around.rs`:
//!   the half of a removal that goes around a volume it did not make:
//!   the record a killed pass leaves,
//!   the continuation that record proves,
//!   and the pass.
//! - `worktree_remove_last_look.rs`:
//!   the one step of a removal that asks its caller that question,
//!   immediately before anything is destroyed.
//! - `worktree_remove_operations.rs`:
//!   the operations of one removal that touch the kernel or start Git,
//!   behind one trait,
//!   and the kernel and Git as they are.
//! - `worktree_remove_hand_over_or_destroy_the_subvolume.rs`:
//!   the destroy of one worktree's subvolume:
//!   the record written before anything is destroyed,
//!   the hand-over to the commit service when it can take the subvolume,
//!   the kernel's destroy here when it cannot,
//!   and the marker that says the files left the path.
//! - `worktree_remove_the_conditions_before_the_destroy.rs`:
//!   the conditions a removal answers before anything is destroyed,
//!   one function each,
//!   and the ending each of them answers.
//! - `worktree_remove_what_the_conditions_allow_before_the_hold.rs`:
//!   the conditions a removal asks before it holds the worktree,
//!   and the registration,
//!   cut-off flag,
//!   destroy decision and foreign volumes it goes on with.
//! - `worktree_remove_when_every_condition_holds.rs`:
//!   the checks one removal makes before anything is destroyed,
//!   in order,
//!   and the destroy or the hand-over that follows them.
//! - `worktree_remove.rs`:
//!   the removal of a clean subvolume worktree by one ioctl,
//!   and the plan of the `git worktree remove` it serves.
//! - `worktree_remove_hand_over_around_a_foreign_volume.rs`:
//!   the removal a service makes around a volume that is not the removal's own,
//!   in the service's own process,
//!   and the words for what was left where a person finds it.
//! - `worktree_remove_hand_over_managed_clone.rs`:
//!   recheck a newly proven clone under its removal claim and refuse an ordinary deletion on failure.
//! - `worktree_remove_hand_over_git_or_cut_off_add_removal.rs`:
//!   the last step of a service removal:
//!   the removal of a cut-off add's folder by this program,
//!   or real Git's own removal with the force a cut-short earlier attempt needs.
//! - `worktree_remove_hand_over_reasons_to_keep_after_the_look.rs`:
//!   the worktree a service removal keeps after its second look:
//!   the processes that keep it,
//!   the complete list of them the service's log records,
//!   and the queued landing that no longer stands.
//! - `worktree_remove_hand_over_the_worktree_a_second_look_judges.rs`:
//!   the worktree a service removal goes on with to its second look,
//!   the path checks,
//!   the registration,
//!   the branch,
//!   the pool,
//!   the Git setup,
//!   the held commits,
//!   the creation and the queued landing,
//!   or the verdict that ends it before the look.
//! - `worktree_remove_hand_over_service_removal.rs`:
//!   the service's own removal of a whole worktree with Git,
//!   and the choice of which destroy a record asks for.
//!
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // removing_a_linked_worktree/index.ts: one `export * from './file'` per module below.
//! ```
/// What becomes of the unshown push notices and unfinished pushes of a linked worktree that Git removes.
pub mod worktree_removal_rescue;

/// The removal of one push's saved record from the snapshot of its removed worktree,
/// and of the snapshot itself once it holds nothing else.
pub mod worktree_removal_rescue_forgetting_a_finished_push;

/// The words a person reads about a held commit,
/// and the paragraph that stops a removal and names the command that finishes it.
pub mod worktree_removal_held_commits_words;

/// Keeping one held commit a record names on a reference of the common Git directory,
/// at the batch's own kept name or beside a name another commit holds.
pub mod worktree_removal_held_commits_keeping;

/// The commit behind a held record this build cannot read,
/// read from its batch's own reference and kept the same way,
/// or the refusal that keeps the worktree.
pub mod worktree_removal_held_commits_unreadable_record;

/// What becomes of the commit a reference lock holds in a linked worktree that Git removes:
/// the service of every linked worktree and the answer the sweep reads.
pub mod worktree_removal_held_commits;

/// The Git work a removal would leave named by nothing:
/// an object only the worktree's own state names,
/// and the worktrees whose state that removal takes with the one it names.
pub mod worktree_removal_keeps_git_work;

/// The lines of a reflog as Git reads them:
/// the two object names one line holds,
/// the message beside them,
/// and whether a file below `logs` is a reflog at all.
pub mod worktree_removal_the_lines_of_a_reflog;

/// The two readings of `git reflog expire --dry-run`'s answer:
/// the answer Git gave for the entries this program read,
/// and whether that answer is about exactly those entries.
pub mod worktree_removal_the_entries_gits_own_expiry_keeps;

/// A worktree's `FETCH_HEAD` bytes without the lines proven to come from a network remote,
/// when a landed removal asks for that filter.
pub mod worktree_removal_the_objects_a_fetch_head_names;

/// The names a worktree's own Git directory holds that a removal deletes with it:
/// the references Git keeps for one worktree,
/// every object a log below `logs` names,
/// and every object the records of an operation that stopped name.
pub mod worktree_removal_the_names_that_die_with_the_worktree;

/// The names that outlive a removal of a worktree:
/// every reference outside the namespaces Git keeps per worktree,
/// and every object a log under the repository's common Git directory names in an entry Git's own expiry keeps.
pub mod worktree_removal_the_names_that_survive_it;

/// The candidates no name that survives the removal reaches:
/// what Git says each one is,
/// the context a question carrying its input in a file needs,
/// and the one walk that answers for all of them at once.
pub mod worktree_removal_what_no_surviving_name_reaches;

/// The pieces every reading of a worktree's own records stands on:
/// the bound one record is read under,
/// the words a refused read is said in,
/// the shape an object name has,
/// the read of one record that may not be there,
/// and the object names one record's text holds.
pub mod worktree_removal_what_a_record_holds;

/// The commit a worktree's `HEAD` names:
/// read from the record in a files repository,
/// and asked of Git where a reftable repository writes its placeholder.
pub mod worktree_removal_detached_head;

/// The records a `git notes merge` that stopped leaves in a worktree's own Git directory,
/// and the sentence a person reads about the commit one of them names.
pub mod worktree_removal_a_notes_merge_that_stopped;

/// One object the worktree's own state names,
/// and the sentence a person reads about it.
pub mod worktree_removal_the_sentence_a_person_reads;

/// The edits a tracked file holds under an `assume-unchanged` or `skip-worktree` mark,
/// which keep the worktree a removal would otherwise take.
/// The sentence a person reads about one tracked file whose edit a mark hides.
pub mod worktree_removal_hidden_edits_sentence;

pub mod worktree_removal_hidden_edits;

/// Whether a registered worktree is an add cut off before its index,
/// and the guard that keeps it when only part of that state holds.
pub mod worktree_removal_cut_off_add_gate;

/// The one question a removal asks about the Git work its destroy would destroy,
/// in the words a person reads,
/// asked by every route at the moment it decides.
pub mod worktree_removal_git_work_it_would_destroy;

/// The plan of a `git worktree remove` that names one directory and no option.
#[cfg(unix)]
pub mod worktree_remove_plan;

/// The directories one removal holds open,
/// the last look at them before the destroy,
/// and the lock that keeps a worktree.
pub mod worktree_removal_holds_the_worktree;

/// The operations of one removal that touch the kernel or start Git,
/// behind one trait,
/// and the kernel and Git as they are.
#[cfg(target_os = "linux")]
pub mod worktree_remove_operations;

/// The destroy of one worktree's subvolume:
/// the record written before anything is destroyed,
/// the hand-over to the commit service when it can take the subvolume,
/// the kernel's destroy here when it cannot,
/// and the marker that says the files left the path.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_remove_hand_over_or_destroy_the_subvolume;

/// The conditions a removal answers before anything is destroyed,
/// one function each,
/// and the ending each of them answers.
#[cfg(target_os = "linux")]
pub mod worktree_remove_the_conditions_before_the_destroy;

/// The conditions a removal asks before it holds the worktree,
/// and the facts it goes on with to that hold.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_remove_what_the_conditions_allow_before_the_hold;

/// The checks one removal makes before anything is destroyed,
/// in order,
/// and the destroy or the hand-over that follows them.
#[cfg(target_os = "linux")]
pub mod worktree_remove_when_every_condition_holds;

/// The removal of a clean subvolume worktree by one ioctl,
/// and the plan of the `git worktree remove` it serves.
#[cfg(target_os = "linux")]
pub mod worktree_remove;

/// What one removal is asked to do,
/// and one question its caller answers while it runs.
#[cfg(target_os = "linux")]
pub mod worktree_remove_request_and_last_look;

/// What a removal does after the subvolume is gone:
/// the snapshots ahead of an add cleared out of the registration,
/// the registration emptied through the descriptors the removal holds,
/// and the words for what still stands when it cannot go.
#[cfg(target_os = "linux")]
pub mod worktree_remove_clears_the_registration;

/// The removal of the folder of a worktree whose add was cut off before its index,
/// file by file through the descriptors the removal holds.
#[cfg(target_os = "linux")]
pub mod worktree_removal_cut_off_add_folder;

/// How one attempt to remove a worktree ended,
/// and what each ending needs of the caller.
pub mod worktree_remove_outcome;

/// The four lines a removal that destroyed a subvolume prints,
/// and the one place that chooses between them.
pub mod worktree_remove_notices;

/// The folder a removal recorded in `failed` left standing while no registration serves it,
/// and the one sentence the next command of the repository says about it.
pub mod worktree_removal_a_folder_a_failed_removal_left;

/// The last look a removal takes at the name it removed,
/// the folder a writer of this program puts back there,
/// and the words for a folder that stays.
#[cfg(target_os = "linux")]
pub mod worktree_removal_the_folder_a_removal_left;

/// The half of a removal that goes around a volume it did not make:
/// the record a killed pass leaves,
/// the continuation that record proves,
/// and the pass.
pub mod worktree_remove_around;

pub mod worktree_remove_hand_over;

/// The removal a service makes around a volume that is not the removal's own,
/// in the service's own process,
/// and the words for what was left where a person finds it.
pub mod worktree_remove_hand_over_around_a_foreign_volume;

pub mod worktree_remove_hand_over_begun_record;

/// What a kept reason means without its changing parts.
pub mod worktree_remove_hand_over_kept_notice_meaning;

pub mod worktree_remove_hand_over_kept_worktree_notice;

/// The warning a removal prints when the service that reads its record was not told.
pub mod worktree_remove_hand_over_queue_and_wake_warning;

pub mod worktree_remove_hand_over_queue_and_wake;

/// The hand-over that writes and queues one worktree removal's record
/// and wakes the service that reads it.
pub(crate) mod worktree_remove_hand_over_queue_and_wake_hand_over;

pub mod worktree_remove_hand_over_records_beside_the_registration;

pub mod worktree_remove_hand_over_service_git_and_pool;

pub mod worktree_remove_hand_over_git_or_cut_off_add_removal;

pub(crate) mod worktree_remove_hand_over_reasons_to_keep_after_the_look;

/// The worktree a service removal goes on with to its second look,
/// or the verdict that ends it before the look.
pub(crate) mod worktree_remove_hand_over_the_worktree_a_second_look_judges;

pub mod worktree_remove_hand_over_service_removal;

pub mod worktree_remove_hand_over_subvolume_delete;

pub mod worktree_remove_registry;

/// Delegated removal of a registered working directory.
pub(crate) mod worktree_deletions_when_git_removes_a_registered_worktree;

/// The landing record the commit service reads for a removal it was handed.
pub(crate) mod worktree_landed_kept_retry_queued_landing;

/// The checkouts that hold files,
/// and which of them has one branch.
pub(crate) mod worktree_removal_the_checkout_of_a_branch;

/// Which checkout a landed worktree's ignored files are compared with,
/// and why that one.
pub(crate) mod worktree_removal_the_checkout_a_landed_commit_is_compared_in;

/// Which checkout the ignored files of a worktree are compared with,
/// and the allowed or refused answer of that comparison.
pub(crate) mod worktree_removal_second_look_ignored_files;

/// The proof that a removal may go,
/// made again immediately before the destruction.
pub mod worktree_removal_second_look;

/// The second the add of a ZFS clone took its snapshot,
/// which dates the ignored files of the clone.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_removal_the_second_a_clones_origin_snapshot_was_taken;

/// Whether another worktree this repository registers stands inside the one a removal names,
/// and the sentence a person reads when one does.
pub mod worktree_removal_a_worktree_inside_keeps_the_outer_one;

/// Whether a worktree whose registration names no folder stands inside the one a removal names,
/// asked of the `.git` files the removal's own walk met.
pub(crate) mod worktree_removal_an_untold_registration_a_pointer_below_names;

/// The three reports a removal can end with.
/// The words of a removal refused because a process is working in the worktree.
pub(crate) mod worktree_remove_process_report;

/// The wrapper's own commit service in a worktree,
/// its processes,
/// and which of its queued jobs is at work there.
pub(crate) mod worktree_removal_own_service_identity;

/// The look,
/// the bounded wait,
/// and the added refusal words
/// when every program in the worktree is the own service's work.
pub(crate) mod worktree_removal_own_service_work;

pub mod worktree_remove_reports;

/// What a removal snapshot kept,
/// promoted to the notices every worktree shows.
pub mod worktree_removal_snapshot_promotion;

/// Whether the worktree a removal snapshot was taken for is gone,
/// refused,
/// or still on its way,
/// judged from the Git directory,
/// the processes that took the snapshot and the checkout.
pub mod worktree_removal_rescue_removal_state;

/// The finish of a removal whose destroy happened and whose registration did not go.
pub mod worktree_removal_interrupted_destroy;

/// The finish of a removal Git carried out part way:
/// the record written before Git runs,
/// and the deletion of what Git left once the registration is gone.
pub(crate) mod worktree_removal_finishes_what_git_left;

/// The list of what stood in a folder when its removal was allowed,
/// and whether anything there is newer.
pub(crate) mod worktree_removal_what_stood_when_it_was_allowed;

/// The finish of a removal a kill cut short,
/// queued by a command and made by the commit service.
pub(crate) mod worktree_removal_finishes_a_removal_cut_short;

/// The `.git` file the commit service's own killed removal deleted,
/// written again so the removal can go on.
pub(crate) mod worktree_removal_puts_back_the_pointer_git_deleted;

/// The finish of a removal a command killed once its destroy happened,
/// and the words for what a person still has to do.
pub mod worktree_removal_finishes_an_interrupted_destroy;

/// The subvolumes this program leaves for the commit service to delete,
/// moved out of a tree that is being removed with one rename and a record.
pub mod worktree_removal_leaves_a_subvolume_for_the_service;

/// The record of one subvolume a removal renamed aside,
/// written before the rename and settled by nothing,
/// and the queueing of its delete that outlives the queue record's own state.
pub mod worktree_removal_leaving_that_outlives_its_record;

/// The look every command makes at those records:
/// the delete of a leaving no queue record owes is queued again,
/// and a place this program may not act on is named for the person.
pub mod worktree_removal_leavings_a_command_queues_again;

/// The removal of the shadow pool a removed worktree's commits were served from,
/// taken after the removal proved the worktree is gone.
pub mod worktree_removal_clears_the_pool;

/// The snapshots this program made ahead of an add,
/// taken out of a worktree's administrative directory before that worktree is removed.
pub mod worktree_removal_clears_the_ahead_pool;

/// The deletion-record fingerprint tied to one service work item,
/// so only a retry of that work skips unchanged entries.
pub(crate) mod worktree_removal_deletions_for_service_work;

/// The entries a removal takes from a worktree,
/// named in the repository's log before anything of them goes.
pub mod worktree_removal_deletions;

/// The words a removal that went around a volume prints,
/// and the line a later add adds to Git's own refusal.
pub mod worktree_removal_goes_around_a_foreign_volume_reports;

/// The record such a removal leaves,
/// and the words a later command shows for it once.
pub mod worktree_removal_goes_around_a_foreign_volume_records;

/// The removal that goes around a subvolume or a mount point it did not make:
/// the look for those volumes,
/// and the report of a removal that could not finish.
pub mod worktree_removal_goes_around_a_foreign_volume;

/// The record a removal writes before its pass empties a worktree around a volume,
/// so a command killed in that pass leaves a state the same command finishes.
pub mod worktree_removal_around_begun;

pub mod worktree_removal_of_a_plain_worktree;

/// The call that tells chromapm a removed worktree's folder is gone.
pub(crate) mod worktree_removal_forgets_the_folder;

/// The clean ordinary worktree's folder handed to the commit service by one rename and a durable record.
pub(crate) mod worktree_removal_plain_folder_hand_over;

/// The service's deletion of the renamed ordinary worktree folder with the held-parent walk.
pub(crate) mod worktree_removal_plain_folder_for_the_service;

/// Queueing one leaving's delete again,
/// for a subvolume and for a plain folder.
pub(crate) mod worktree_removal_leaving_queueing;
pub mod worktree_removal_of_a_plain_worktree_old;
pub mod worktree_removal_of_a_plain_worktree_resume;
/// Whether everything Git reports about a worktree is an entry missing from it,
/// which is the state a removal that was killed in the middle leaves.
pub mod worktree_removal_only_deletions;

/// The subvolumes this program left inside a worktree for its commit service to delete,
/// moved out of that tree before its removal hands anything to the kernel or to Git.
pub mod worktree_removal_takes_its_pending_deletions;

/// The refusal's name,
/// re-exported from the file that holds it.
pub mod origin_refusal;

/// Each cause's step word,
/// form,
/// record rule and message.
pub mod origin_refusal_answers;

/// Each cause's own name and the step word a record files it under.
pub mod origin_refusal_answers_receipt_words;

/// The clone and the slot a refusal names.
pub mod origin_refusal_answers_named_object;

/// The cause sentence a message prints,
/// with the mark's two counts.
pub mod origin_refusal_causes;

/// The three forms of message and the ways forward.
pub mod origin_refusal_words;

/// Main's files and ignore rules,
/// read once for a leftover folder's comparison.
pub(crate) mod worktree_removal_leftover_main_rules;

/// The small folder proving a folder is a leftover,
/// and the last look's main commit and blocker entry.
pub(crate) mod worktree_removal_leftover_proofs;

/// The entry kinds and the comparison of one entry with main.
pub(crate) mod worktree_removal_leftover_folder_entry;

/// The depth-first walk over a leftover folder and the comparison of its entries with main.
pub(crate) mod worktree_removal_leftover_folder_files;

/// Whether every file of a kept leftover folder is ignored by main's rules or equals main.
pub(crate) mod worktree_removal_leftover_folder_comparison;

/// The notice that a leftover folder was removed,
/// its record and its once-only reader.
pub(crate) mod worktree_removal_leftover_notices;

/// The durable proof and queue item of a leftover folder,
/// and the exact queue names its request uses.
pub(crate) mod worktree_removal_leftover_records;

/// The command's look at the proof folder,
/// queueing a look only when main moved or the blocker changed or went.
pub(crate) mod worktree_removal_leftover_requeue;

/// The service's removal of one leftover folder of a landed worktree.
pub(crate) mod worktree_removal_leftover_folder;

/// Whether a held worktree's recorded holders still run,
/// and the retry a command starts once they are gone.
pub(crate) mod worktree_removal_held_worktrees;

/// When one branch reflog first named a commit and the reflog line fields it reads.
pub(crate) mod worktree_branch_reflog_tip_move;

/// The held-before parse of one witness reflog text.
pub(crate) mod worktree_branch_reflog_witness;

/// The commits a branch's own reflog says it was made from and moved between.
pub mod worktree_branch_reflog;

/// Which of two branches was made from the other,
/// and so whether a merge between them landed work.
pub(crate) mod worktree_branch_which_was_made_from_which;

/// Branch tips still present in the original merge destination.
pub(crate) mod worktree_branch_tips_merged_into_a_destination;

/// Whether another branch still builds on a branch whose work landed.
pub(crate) mod worktree_branch_others_still_build_on;

/// The optional tip-kept reason field of a kept-worktree retry record.
pub(crate) mod worktree_landed_kept_retry_tip_reason;

/// Queued landing checks and records kept for subsequent removal sweeps.
pub(crate) mod worktree_landed_kept_retry;

/// Forgetting one kept-worktree retry record only while it is the record a sweep read.
pub(crate) mod worktree_landed_kept_retry_forgetting;

/// The finish of one service removal once its path proved the worktree gone.
pub(crate) mod worktree_remove_hand_over_finished_removal;

/// The scripted pool every control of this folder drives.
/// Never part of the release executable.
#[cfg(test)]
#[path = "origin_fixtures_tests.rs"]
pub(crate) mod fixtures;
