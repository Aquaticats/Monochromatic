//! The `git commit` command: prepares the commit aside, asks the service to land it, and reports.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `held_commit_settle_move.rs`:
//!   the one branch write of a settlement,
//!   the reference a batch's commit is kept on until that write,
//!   and what the batch owes around it.
//! - `service_commit_args.rs`:
//!   which commit command lines the commit service covers,
//!   and the message they stand for.
//! - `service_commit_args_editor_opening.rs`:
//!   whether a `commit` command line opens an editor.
//! - `service_commit_args_fixed_message.rs`:
//!   the arguments of a commit Git built,
//!   rewritten so that the message the person already typed is used as it is and no editor opens.
//! - `service_commit_args_message.rs`:
//!   the commit message Git makes of the `-m` texts when no editor opens.
//! - `service_commit_looking_for_what_landed.rs`:
//!   the look for the commit a request that was already sent made,
//!   once its answer was lost.
//! - `service_commit_saved_message.rs`:
//!   the file a typed message is kept in when the commit it belonged to cannot be made.
//! - `service_commit_starts_the_server.rs`:
//!   the first thing a commit does about the service:
//!   start the server itself when nothing answers,
//!   and say why when it does not come up.
//! - `service_commit_stop_without_a_route.rs`:
//!   the stop a commit gives when its worktree has no route to the commit service.
//! - `service_commit_tree_ownership.rs`:
//!   which end of a commit's scratch tree a submitted request leaves it to.
//! - `service_commit_waiting_notices.rs`:
//!   the submission of a prepared commit whose waiting notices are written away from the thread that waits.
//! - `service_message_the_identity.rs`:
//!   the identities a commit the service lands records.
//! - `facts_of_the_commit_an_amend_replaces.rs`:
//!   what an amend takes from the commit it replaces:
//!   parents,
//!   message and author.
//! - `service_amend_replayed_the_commit_made_again.rs`:
//!   the commit an amend makes on the branch as it is now:
//!   where it is written,
//!   how it is signed,
//!   and the request that lands it.
//! - `service_message_the_text_steps.rs`:
//!   the text steps of a commit's message in the order Git applies them.
//! - `service_message_what_a_commit_says.rs`:
//!   the message and subject of an existing commit,
//!   read for an amend or a fixup.
//! - `service_message.rs`:
//!   the message and identities of a service commit,
//!   made as native `git commit` makes them.
//! - `service_commit_input_notes_and_embedded_commit.rs`:
//!   the small steps of a service commit and the commit the service builds itself.
//! - `service_native.rs`:
//!   the commits real Git builds for the service:
//!   an editor,
//!   a signature,
//!   and what the service does not embed.
//! - `service_prepare_ready_shapes.rs`:
//!   the shapes a service preparation hands back.
//! - `service_commit_requests_and_landing_report.rs`:
//!   the requests of a service commit and what a landed commit leaves for the person.
//! - `service_commit_after_a_failure.rs`:
//!   what a commit does when the service answered without landing it:
//!   the words for content a prune removed,
//!   and the aftermath of a service that failed or went silent.
//! - `service_commit_fitting_request.rs`:
//!   whether the request the embedded route would send fits the one line the service reads.
//! - `service_prepare_changes_config_and_pathspec_steps.rs`:
//!   the smaller steps of a service preparation.
//! - `service_prepare_selection_refusals.rs`:
//!   the findings a preparation ends with when the selection the command line makes cannot be committed.
//! - `service_prepare_unmerged_staging.rs`:
//!   the staging start that puts every unmerged file's working copy into the commit's own index.
//! - `service_prepare_own_git_steps.rs`:
//!   the two Git steps a service preparation starts itself,
//!   with the face a task of the runtime asks.
//! - `service_prepare_what_it_reads.rs`:
//!   what a preparation reads once before it stages anything:
//!   the layout,
//!   the selection,
//!   the capture,
//!   the scratch directory,
//!   and the two index files.
//! - `service_prepare_the_policies.rs`:
//!   the policies a preparation runs over the commit's own index.
//! - `service_replay.rs`:
//!   the retry of a commit the service sent back:
//!   the captured change merged onto the branch,
//!   never prepared again from the worktree.
//! - `service_replay_conclusion.rs`:
//!   the refusal of a conclusion whose operation another command ended while the commit was prepared.
//! - `service_prepare_the_ready_shape.rs`:
//!   the shape every ending of a preparation shares,
//!   and the conclusion state a retry is compared against.
//! - `service_replay_line_text.rs`:
//!   the small text steps of the replay of captured changes.
//! - `service_replay_the_captured_change.rs`:
//!   what a first preparation captured,
//!   kept for the retry,
//!   and the records a replay speaks in.
//! - `service_amend_replayed.rs`:
//!   the commit an amend makes when the branch moved under it:
//!   the amended commit's own author,
//!   committer,
//!   message and signature,
//!   on the replayed tree,
//!   on top of the branch as it is now.
//! - `service_commit_line_reissued.rs`:
//!   the command line a commit is built again with once its editor has run and the branch moved.
//! - `service_commit_attempt_values.rs`:
//!   the values one commit command carries from the first attempt of its loop to the last.
//! - `service_commit_rebuild_ceiling.rs`:
//!   how long a commit whose branch moved under its build is built again,
//!   and the line that says so.
//! - `service_commit_after_a_moved_branch.rs`:
//!   what a commit does when the service answers that the branch moved under it.
//! - `service_commit_request_of.rs`:
//!   the request one attempt of a commit sends:
//!   the amended commit landing as a new one,
//!   the commit Git builds,
//!   or the commit the service builds from captured changes.
//! - `service_commit_the_answers_of_the_service.rs`:
//!   what one commit does with the answer the service gave:
//!   a landed commit,
//!   a commit held behind a reference lock,
//!   an attempt to prepare again,
//!   and the two ways the service says nothing landed.
//! - `service_replay_capture_order.rs`:
//!   the capture order of every shared path of a replay,
//!   from one walk over the history.
//! - `service_replay_the_word_pass.rs`:
//!   the word-level second pass over the files a line merge could not settle.
//! - `service_replay_the_merge_onto_the_branch.rs`:
//!   the tree the captured change makes,
//!   the merge of it onto the branch as it is now,
//!   and the commit that landed first on a path that still conflicts.
//! - `service_prepare_the_commit_index.rs`:
//!   the commit's own index,
//!   from the change a retry captured or from the working copy the command line selects.
//! - `service_prepare.rs`:
//!   the answers service prepare holds.
//! - `service_commit.rs`:
//!   the commit command's path through the commit service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_commit_command/index.ts: one `export * from './file'` per module below.
//! ```
/// The one branch write of a settlement,
/// and what the batch owes around it.
pub mod held_commit_settle_move;

/// What a preparation reads once before it stages anything:
/// the layout,
/// the selection,
/// the capture,
/// the scratch directory,
/// and the two index files.
pub mod service_prepare_what_it_reads;

/// The commit's own index,
/// from the change a retry captured or from the working copy the command line selects.
pub mod service_prepare_the_commit_index;

/// The shape every ending of a preparation shares,
/// and the conclusion state a retry is compared against.
pub mod service_prepare_the_ready_shape;

/// The policies a preparation runs over the commit's own index.
pub mod service_prepare_the_policies;

pub mod service_prepare;

/// The findings a preparation ends with when the selection the command line makes cannot be committed.
pub mod service_prepare_selection_refusals;

/// The staging start that puts every unmerged file's working copy into the commit's own index.
pub mod service_prepare_unmerged_staging;

/// The staging step of a preparation,
/// for a control that asks it directly.
#[cfg(test)]
pub mod service_prepare_exclude_or_stop_for_test;

/// The file a typed message is kept in when the commit it belonged to cannot be made.
pub mod service_commit_saved_message;

/// The shapes a service preparation hands back.
pub mod service_prepare_ready_shapes;

/// The two Git steps a service preparation starts itself,
/// with the face a task of the runtime asks.
pub mod service_prepare_own_git_steps;

/// The smaller steps of a service preparation.
pub mod service_prepare_changes_config_and_pathspec_steps;

/// The commit message Git makes of the `-m` texts when no editor opens.
pub mod service_commit_args_message;

/// The arguments of a commit Git built,
/// rewritten so that the message the person already typed is used as it is and no editor opens.
pub mod service_commit_args_fixed_message;

/// Which commit command lines the commit service covers,
/// and the message they stand for.
pub mod service_commit_args;

/// Whether a `commit` command line opens an editor.
pub mod service_commit_args_editor_opening;

/// The command line a commit is built again with once its editor has run and the branch moved.
pub mod service_commit_line_reissued;

/// The values one commit command carries from the first attempt of its loop to the last.
pub mod service_commit_attempt_values;

/// What one commit does with the answer the service gave.
pub mod service_commit_the_answers_of_the_service;

/// The commit command's path through the commit service.
pub mod service_commit;

/// What a commit does when the service answers that the branch moved under it.
pub mod service_commit_after_a_moved_branch;

/// Which end of a commit's scratch tree a submitted request leaves it to.
pub mod service_commit_tree_ownership;

/// The look for the commit a request that was already sent made,
/// once its answer was lost.
pub mod service_commit_looking_for_what_landed;

/// The stop a commit gives when its worktree has no route to the commit service.
pub mod service_commit_stop_without_a_route;

/// The small steps of a service commit and the commit the service builds itself.
pub mod service_commit_input_notes_and_embedded_commit;

/// Whether the request the embedded route would send fits the one line the service reads.
pub mod service_commit_fitting_request;

/// The requests of a service commit and what a landed commit leaves for the person.
pub mod service_commit_requests_and_landing_report;

/// The request one attempt of a commit sends:
/// the amended commit landing as a new one,
/// the commit Git builds,
/// or the commit the service builds from captured changes.
pub mod service_commit_request_of;

/// What a first preparation captured,
/// kept for the retry,
/// and the records a replay speaks in.
pub mod service_replay_the_captured_change;

/// The capture order of every shared path of a replay,
/// from one walk over the history.
pub mod service_replay_capture_order;

/// The word-level second pass over the files a line merge could not settle.
pub mod service_replay_the_word_pass;

/// The tree the captured change makes,
/// the merge of it onto the branch as it is now,
/// and the commit that landed first on a path that still conflicts.
pub mod service_replay_the_merge_onto_the_branch;

/// The retry of a commit the service sent back:
/// the captured change merged onto the branch,
/// never prepared again from the worktree.
pub mod service_replay;

/// The small text steps of the replay of captured changes.
pub mod service_replay_line_text;

/// The message and identities of a service commit,
/// made as native `git commit` makes them.
/// The identities a commit the service lands records.
pub mod service_message_the_identity;

/// The message and subject of an existing commit,
/// read for an amend or a fixup.
pub mod service_message_what_a_commit_says;

/// The text steps of a commit's message in the order Git applies them.
pub mod service_message_the_text_steps;

pub mod service_message;

/// What an amend takes from the commit it replaces:
/// parents,
/// message and author.
pub mod facts_of_the_commit_an_amend_replaces;

/// The refusal of a conclusion whose operation another command ended while the commit was prepared.
pub mod service_replay_conclusion;

/// The commit an amend makes when the branch moved under it:
/// the amended commit's own author,
/// committer,
/// message and signature,
/// on the replayed tree,
/// on top of the branch as it is now.
/// The commit an amend makes on the branch as it is now,
/// its fields,
/// and the request that lands it.
pub mod service_amend_replayed_the_commit_made_again;

pub mod service_amend_replayed;

/// The commits real Git builds for the service:
/// an editor,
/// a signature,
/// and what the service does not embed.
pub mod service_native;

/// How long a commit whose branch moved under its build is built again,
/// and the line that says so.
pub mod service_commit_rebuild_ceiling;

/// The submission of a prepared commit whose waiting notices are written away from the thread that waits.
pub mod service_commit_waiting_notices;

/// What a commit does when the service answered without landing it:
/// the words for content a prune removed,
/// and the aftermath of a service that failed or went silent.
pub mod service_commit_after_a_failure;

/// The first thing a commit does about the service:
/// start the server itself when nothing answers,
/// and say why when it does not come up.
pub mod service_commit_starts_the_server;
