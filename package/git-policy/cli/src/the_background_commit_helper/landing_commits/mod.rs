//! Lands a batch of prepared commits on a branch and updates the index without starting Git.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `held_commit_replay.rs`:
//!   the change of a held commit put onto the branch as it is now,
//!   when that branch moved while the lock stood.
//! - `held_commit_settle_outcomes.rs`:
//!   what became of one held commit when a settlement looked at it,
//!   and the journal line the service writes about it.
//! - `held_commit_settle_what_stands_in_the_way.rs`:
//!   the reference locks that can refuse the branch write,
//!   the ones standing,
//!   and whether a settlement may remove one at all.
//! - `held_commit_words.rs`:
//!   what the wrapper says about a commit that a reference lock keeps off its branch.
//! - `housekeeping_of_one_round.rs`:
//!   how long one round may go on starting housekeeping,
//!   and what it leaves for a later round.
//! - `maintenance_decision.rs`:
//!   automatic maintenance decision:
//!   config record parsing and the enable and detach rules.
//! - `maintenance_run.rs`:
//!   running automatic maintenance after a landing:
//!   the config read,
//!   then `git maintenance run --auto`.
//! - `owed_index_entries.rs`:
//!   how the repair reads one entry of a tree or an index,
//!   and the listings it compares.
//! - `owed_index_repair_the_commit_index_writes.rs`:
//!   the writes the repair makes to the commit's own index.
//! - `owed_index_repair_the_entries_it_reads.rs`:
//!   what the repair reads about one path:
//!   the entries in which the commit's own index differs from the live index,
//!   and the object the worktree holds there.
//! - `owed_index_repair.rs`:
//!   the repair that repeats a landed batch's owed index update for the entries the landing left.
//! - `owed_index_update.rs`:
//!   the record of an index update a landed batch owes.
//! - `preparation_notice.rs`:
//!   the preparation of a commit that the service lands,
//!   for every command line.
//!   The notices a commit's preparation prints on standard error,
//!   given to the descriptor under a ceiling.
//! - `scan_awaited_under_a_ceiling.rs`:
//!   a scan of the processes run on the blocking pool and awaited under a ceiling.
//! - `service_branch_shows.rs`:
//!   what the branch shows once the commit service went silent after a commit was prepared.
//! - `service_built_checks.rs`:
//!   what a commit Git built adds to the branch,
//!   answered from the object store without starting Git.
//! - `service_busy.rs`:
//!   what the one landing thread is doing,
//!   shared with the threads that talk to waiting clients.
//! - `service_busy_answers_and_name_checks.rs`:
//!   the answers the landing board gives and the checks on the names it keeps.
//! - `service_busy_withdrawals_beside_a_stuck_write.rs`:
//!   a withdrawal answered on the connection thread while the landing thread is stuck,
//!   and the ceiling that bounds what the record remembers.
//! - `service_busy_words_of_a_stuck_write.rs`:
//!   the words a waiting client reads about the write the landing thread is inside.
//! - `service_captures.rs`:
//!   the service's memory of when the bytes of the commits it landed were captured,
//!   per worktree.
//! - `service_head.rs`:
//!   whether a worktree's head still names the branch a commit was prepared on.
//! - `service_journal.rs`:
//!   the commit service's journal and its restart decisions.
//! - `service_journal_file_names.rs`:
//!   what the files of the commit service's journal are called.
//! - `conclusion_state_copy.rs`:
//!   the copy the service keeps of the conclusion state a landed commit removes.
//! - `service_journal_intent_text_and_parse.rs`:
//!   the text form of a batch intent:
//!   written and parsed.
//! - `held_commit_record.rs`:
//!   the record of a commit a reference lock keeps off its branch:
//!   what the branch was,
//!   what it goes to,
//!   the locks that held the write off,
//!   and when the commit was held.
//! - `held_commit_settle.rs`:
//!   moving the branch of a held commit once nothing stands in the way,
//!   and finishing what the landing owes after the move.
//! - `held_commit_settle_carrying_the_change.rs`:
//!   the change of a held batch carried onto the branch as it is now.
//! - `held_commit_settle_the_intent_of_a_batch.rs`:
//!   the records a settlement reads before it decides anything:
//!   the batch's intent,
//!   the finished record of a batch whose intent is gone,
//!   and whether the branch already holds the commit the batch made.
//! - `service_journal_records_read_from_the_journal.rs`:
//!   what the records in the journal say,
//!   and which of them a journal may forget.
//! - `held_commit_settle_what_the_move_owes.rs`:
//!   what a settlement owes after the move:
//!   the index lock taken again,
//!   the entries installed under it,
//!   and the conclusion state,
//!   the push and the owed record that follow.
//! - `service_land.rs`:
//!   the commit service's serialized step.
//! - `service_land_attempt_after_the_move.rs`:
//!   the head read again,
//!   the index installed,
//!   and the answer every landed place gets.
//! - `service_land_attempt_batch_built.rs`:
//!   the commits of one attempt's batch,
//!   the commit its branch is about to name,
//!   the row its move writes in the reflog,
//!   and the record the journal holds of it.
//! - `service_land_attempt_branch_move.rs`:
//!   the one branch write of an attempt:
//!   the scratch reference's removal,
//!   the transaction,
//!   and the words that say what the write is doing.
//! - `service_land_attempt_index_lock.rs`:
//!   the index lock of one attempt,
//!   the checked-out branch read again under it,
//!   and the places whose client went away while the lock was awaited.
//! - `service_land_attempt_owed_and_witness.rs`:
//!   what one attempt's batch owes,
//!   and the index file the landing saw,
//!   recorded under the lock before the branch moves.
//! - `service_land_attempt_reads.rs`:
//!   what one attempt reads before it writes anything:
//!   the commit the branch names,
//!   the parents an amend replaces,
//!   the places that still want their commit,
//!   and whether their content is still there.
//! - `service_land_attempt_refused_move.rs`:
//!   what an attempt does when its branch write did not happen:
//!   wait out the lock that refused it,
//!   hold the commit behind that lock,
//!   or build the batch again because the branch moved.
//! - `service_land_attempt_values.rs`:
//!   the values one attempt of a landing carries from step to step,
//!   and the checks that a batch may land at all.
//! - `service_land_batch_body.rs`:
//!   the landing itself:
//!   one batch written,
//!   journaled and moved onto a branch.
//! - `service_land_batch_import_stream_and_overlaps.rs`:
//!   the `fast-import` stream that makes one commit per request of a batch,
//!   the marks it exports,
//!   and the tests of which requests of a batch touch the same paths.
//! - `service_land_branch_move_transaction.rs`:
//!   the two command lines a landing writes for its branch:
//!   the question that reads the commit it names and the transaction that moves it.
//! - `service_land_context.rs`:
//!   what the commit service needs to land a batch.
//! - `service_land_copy.rs`:
//!   what the commit service's landing does once the branch has moved:
//!   index entries and conclusion state.
//! - `service_land_finish.rs`:
//!   the batches a restart finishes or drops,
//!   and what it reports about each.
//! - `service_land_finish_after_the_move.rs`:
//!   the conclusion state and the index update that follow a batch's branch move,
//!   recorded so that a restart never replays the index over what another program staged.
//! - `service_land_finish_branch_questions.rs`:
//!   the answers service land finish branch questions holds.
//! - `service_land_finish_replay_gate.rs`:
//!   whether a restart may replay an open batch's index update,
//!   and the two words a settlement comes to.
//! - `service_land_follow.rs`:
//!   the answers service land follow holds.
//! - `service_land_follow_index_reset.rs`:
//!   the answers service land follow index reset holds.
//! - `service_land_follow_index_reset_git_questions.rs`:
//!   how one step of the index reset asks Git,
//!   on a thread and on the runtime,
//!   and what answer it stands for.
//! - `service_land_follow_index_reset_paths.rs`:
//!   the paths a reset installs,
//!   as the bytes `git reset` reads them:
//!   a pathspec that names one path from the top of the worktree,
//!   a NUL-separated list of them,
//!   and the names that differ between two commits.
//! - `service_land_git_steps_and_import_stream.rs`:
//!   the Git steps of a landing,
//!   the import stream of a batch and the overlap tests of its requests.
//! - `service_land_hold_a_batch.rs`:
//!   what a landing does when a reference lock keeps its branch where it is,
//!   and what it gives back when a batch will never land.
//! - `service_land_kept_commit.rs`:
//!   the commit of a batch a recovery drops,
//!   kept on `refs/cli-git/kept/<number>`.
//! - `service_land_objects_of_batch.rs`:
//!   the objects a batch lands:
//!   the commit Git built,
//!   or the commits made from the requests' changes.
//! - `service_land_outcomes.rs`:
//!   what became of one request of a batch,
//!   and the announcement a landing makes when none of its clients is told anything.
//! - `service_land_record_the_batch.rs`:
//!   the record a landing puts in the journal before it moves a branch,
//!   and the reflog row that move writes.
//! - `service_land_reference_lock.rs`:
//!   what a landing does when its branch write is refused while the branch is still where the batch found it:
//!   the reference locks that stand,
//!   the bounded wait for a live holder,
//!   and the words for the locks nothing proves gone.
//! - `service_land_reflog.rs`:
//!   the reflog message the branch move writes:
//!   the commit's kind in Git's own words and the first line of its message.
//! - `service_land_requests_whose_client_is_gone.rs`:
//!   which requests of a batch a landing still makes,
//!   given which of their clients went away before their commits landed.
//! - `service_land_settings.rs`:
//!   takes the index lock for a batch that is ready to land.
//!   What became of one request of a batch,
//!   and the announcement a landing makes when nobody is told.
//!   What a landing starts with:
//!   how many times its batch may be built again,
//!   and what it reads once.
//! - `service_land_side_reference_write.rs`:
//!   the face a landing's code calls for its own side references,
//!   re-exporting the four files beside it under the names callers use.
//! - `service_land_start.rs`:
//!   the witness of the live index file as the landing found it under the index lock,
//!   recorded in the journal,
//!   and the comparison a replay makes with it.
//! - `service_land_take_index_lock.rs`:
//!   takes the index lock for a batch that is ready to land,
//!   notes the wait in the timing and the log,
//!   starts making the markers of the two batches after it,
//!   and cleans up when the lock is refused.
//! - `service_land_without_its_scratch_reference.rs`:
//!   the batch whose own scratch reference the write did not prove:
//!   it lands as real Git lands a commit,
//!   and the person is told once that the extra protection was not in place.
//! - `service_landed_aftermath.rs`:
//!   what a landed commit leaves the command to do:
//!   its result and the work after it.
//! - `service_object_questions_left_to_git.rs`:
//!   the object questions a declined in-process reader leaves to Git:
//!   a commit's own bytes and whether the objects a request names are gone.
//! - `service_rules_precompile.rs`:
//!   the service's warm of the compiled forbidden-strings rules,
//!   off the commit's path.
//! - `service_scratch_abandonment.rs`:
//!   which commit scratch trees a later command takes for abandoned,
//!   and which it leaves alone because their owner still runs.
//! - `service_scratch_ref_marker_of_a_batch.rs`:
//!   the record that names the worktree of a batch's scratch reference,
//!   so a restart can remove a reference whose landing was killed before its intent.
//! - `service_scratch_ref_names_and_values.rs`:
//!   the names of a landing's side references,
//!   how a reference's value is read,
//!   the one write of a side reference,
//!   and the line that says one was left where it is.
//! - `service_scratch_ref_of_a_dropped_batch.rs`:
//!   the face a caller on a thread asks of the removal of a batch's scratch reference,
//!   once the commit it holds is kept.
//! - `service_scratch_ref_of_a_dropped_batch_awaiting.rs`:
//!   the same removals as the face a task of the runtime awaits,
//!   every Git child and every look at an intent a job of the pool.
//! - `service_scratch_renewal.rs`:
//!   the renewal that keeps a commit's scratch tree from aging out while the command that owns it lives.
//! - `side_reference_written_here.rs`:
//!   the reference that keeps a batch's commits reachable until its branch moves,
//!   written by the landing itself where that write is provably Git's,
//!   and left to Git everywhere else.
//! - `the_answer_of_one_git_step_of_a_side_reference.rs`:
//!   what became of one Git step of a landing's own side reference,
//!   and the sentence a step that a stop or a ceiling ended keeps for the landing that answers.
//! - `the_clause_a_commit_no_reference_proves.rs`:
//!   the clause a sentence about a commit ends with when no reference is proven to name it.
//! - `the_commit_a_side_reference_did_not_keep.rs`:
//!   the commit a write did not prove:
//!   the reference it is kept on,
//!   the sentence the person reads,
//!   letting go of the batch's own reference,
//!   and the tip a batch built that its reference did not hold.
//! - `the_record_of_an_owed_index_update.rs`:
//!   the index update one landed batch still owes:
//!   its shape,
//!   how a batch's intent becomes one,
//!   and the records a Git directory holds.
//! - `the_side_references_a_commit_is_kept_on.rs`:
//!   the write named for each reference of the wrapper's own:
//!   the one a commit that did not land is kept on,
//!   the shared one of a batch,
//!   and a named side reference.
//! - `the_write_of_a_side_reference.rs`:
//!   the write itself:
//!   made once more only when the wait for it ended without an answer,
//!   never replacing a reference another command wrote,
//!   answered by the reference's own value,
//!   and the words a person reads when Git refused it.
//! - `unreachable_git_dir_proven_gone.rs`:
//!   what the filesystem proves about a Git directory the service can no longer resolve.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // landing_commits/index.ts: one `export * from './file'` per module below.
//! ```
/// Automatic maintenance decision:
/// config record parsing and the enable and detach rules.
pub mod maintenance_decision;

/// Running automatic maintenance after a landing:
/// the config read,
/// then `git maintenance run --auto`.
pub mod maintenance_run;

/// The record a landing puts in the journal before it moves a branch,
/// and the reflog row that move writes.
pub mod service_land_record_the_batch;

/// Which requests of a batch a landing still makes,
/// given which of their clients went away before their commits landed.
pub mod service_land_requests_whose_client_is_gone;

/// The commit service's serialized step.
pub mod service_land;

/// A scan of the processes run on the blocking pool and awaited under a ceiling.
pub mod scan_awaited_under_a_ceiling;

/// What the commit service needs to land a batch.
pub mod service_land_context;

/// Takes the index lock for a batch that is ready to land.
/// What became of one request of a batch,
/// and the announcement a landing makes when nobody is told.
/// What a landing starts with:
/// how many times its batch may be built again,
/// and what it reads once.
pub mod service_land_settings;

/// The values one attempt of a landing carries from step to step,
/// and the checks that a batch may land at all.
pub mod service_land_attempt_values;

/// What one attempt of a landing reads before it writes anything.
pub mod service_land_attempt_reads;

/// The commits of one attempt's batch and the record the journal holds of it.
pub mod service_land_attempt_batch_built;

/// The index lock of one attempt,
/// and the two questions asked with it held.
pub mod service_land_attempt_index_lock;

/// What one attempt's batch owes,
/// and the index file the landing saw.
pub mod service_land_attempt_owed_and_witness;

/// The one branch write of an attempt.
pub mod service_land_attempt_branch_move;

/// What an attempt does when its branch write did not happen.
pub mod service_land_attempt_refused_move;

/// The head read again after the move,
/// the index installed,
/// and the answer.
pub mod service_land_attempt_after_the_move;

/// The landing itself:
/// one batch written,
/// journaled and moved onto a branch.
pub mod service_land_batch_body;

/// The reflog message the branch move writes:
/// the commit's kind in Git's own words and the first line of its message.
pub mod service_land_reflog;

pub mod service_land_outcomes;

pub mod service_land_take_index_lock;

/// The two command lines a landing writes for its branch:
/// the question that reads the commit it names and the transaction that moves it.
pub mod service_land_branch_move_transaction;

/// The Git steps of a landing,
/// the import stream of a batch and the overlap tests of its requests.
pub mod service_land_git_steps_and_import_stream;

/// What became of one Git step of a landing's own side reference,
/// and the sentence a step that a stop or a ceiling ended keeps.
pub mod the_answer_of_one_git_step_of_a_side_reference;

/// The write of one of a landing's own side references,
/// and the words a person reads when Git refused it.
pub mod the_write_of_a_side_reference;

/// The write named for each reference of the wrapper's own.
pub mod the_side_references_a_commit_is_kept_on;

/// The commit a landing's own side reference did not prove,
/// and the tip a batch built that it did not hold.
pub mod the_commit_a_side_reference_did_not_keep;

/// The face a landing's code calls for its own side references,
/// re-exporting the four files beside it under the names callers use.
pub mod service_land_side_reference_write;

/// The batch whose own scratch reference the write did not prove:
/// it lands as real Git lands a commit,
/// and the person is told once that the extra protection was not in place.
pub mod service_land_without_its_scratch_reference;

/// The objects a batch lands:
/// the commit Git built,
/// or the commits made from the requests' changes.
pub mod service_land_objects_of_batch;

/// The reference that keeps a batch's commits reachable until its branch moves,
/// written by the landing itself where that write is provably Git's,
/// and left to Git everywhere else.
pub mod side_reference_written_here;

/// What the commit service's landing does once the branch has moved:
/// index entries and conclusion state.
pub mod service_land_copy;

pub mod service_land_follow;

/// How one step of the index reset asks Git,
/// on a thread and on the runtime,
/// and what answer it stands for.
pub mod service_land_follow_index_reset_git_questions;

/// The paths a reset installs,
/// as the bytes `git reset` reads them:
/// a pathspec that names one path from the top of the worktree,
/// a NUL-separated list of them,
/// and the names that differ between two commits.
pub mod service_land_follow_index_reset_paths;

/// What a landing does when its branch write is refused while the branch is still where the batch found it:
/// the reference locks that stand,
/// the bounded wait for a live holder,
/// and the words for the locks nothing proves gone.
pub mod service_land_reference_lock;

/// The copy the service keeps of the conclusion state a landed commit removes.
pub mod conclusion_state_copy;

/// The index update one landed batch still owes:
/// its shape,
/// and how a batch's intent becomes one.
pub mod the_record_of_an_owed_index_update;

/// The record of an index update a landed batch owes.
pub mod owed_index_update;

/// What the repair reads about one path:
/// the entries in which the commit's own index differs from the live index,
/// and the object the worktree holds there.
pub mod owed_index_repair_the_entries_it_reads;

/// The writes the repair makes to the commit's own index.
pub mod owed_index_repair_the_commit_index_writes;

/// The repair that repeats a landed batch's owed index update for the entries the landing left.
pub mod owed_index_repair;

/// How the repair reads one entry of a tree or an index,
/// and the listings it compares.
pub mod owed_index_entries;

pub mod service_land_start;

/// The clause a sentence about a commit ends with when no reference is proven to name it.
pub mod the_clause_a_commit_no_reference_proves;

/// The service's warm of the compiled forbidden-strings rules,
/// off the commit's path.
pub mod service_rules_precompile;

/// The preparation of a commit that the service lands,
/// for every command line.
/// The notices a commit's preparation prints on standard error,
/// given to the descriptor under a ceiling.
pub mod preparation_notice;

/// The renewal that keeps a commit's scratch tree from aging out while the command that owns it lives.
pub mod service_scratch_renewal;

/// Which commit scratch trees a later command takes for abandoned,
/// and which it leaves alone because their owner still runs.
pub mod service_scratch_abandonment;

/// What the branch shows once the commit service went silent after a commit was prepared.
pub mod service_branch_shows;

/// What a landed commit leaves the command to do:
/// its result and the work after it.
pub mod service_landed_aftermath;

/// The service's memory of when the bytes of the commits it landed were captured,
/// per worktree.
pub mod service_captures;

/// How long one round may go on starting housekeeping,
/// and what it leaves for a later round.
pub mod housekeeping_of_one_round;

/// What the filesystem proves about a Git directory the service can no longer resolve.
pub mod unreachable_git_dir_proven_gone;

/// Whether a worktree's head still names the branch a commit was prepared on.
pub mod service_head;

/// What a commit Git built adds to the branch,
/// answered from the object store without starting Git.
pub mod service_built_checks;

/// The object questions a declined in-process reader leaves to Git:
/// a commit's own bytes and whether the objects a request names are gone.
pub mod service_object_questions_left_to_git;

/// The conclusion state and the index update that follow a batch's branch move,
/// recorded so that a restart never replays the index over what another program staged.
pub mod service_land_finish_after_the_move;

/// Whether a restart may replay an open batch's index update,
/// and the two words a settlement comes to.
pub mod service_land_finish_replay_gate;

/// The batches a restart finishes or drops,
/// and what it reports about each.
pub mod service_land_finish;

/// The names of a landing's side references,
/// how a reference's value is read,
/// the one write of a side reference,
/// and the line that says one was left where it is.
pub mod service_scratch_ref_names_and_values;

/// The face a caller on a thread asks of the removal of a batch's scratch reference,
/// once the commit it holds is kept.
pub mod service_scratch_ref_of_a_dropped_batch;

/// The same removals as the face a task of the runtime awaits,
/// every Git child and every look at an intent a job of the pool.
pub mod service_scratch_ref_of_a_dropped_batch_awaiting;

/// The record that names the worktree of a batch's scratch reference,
/// so a restart can remove a reference whose landing was killed before its intent.
pub mod service_scratch_ref_marker_of_a_batch;

/// The record of a commit a reference lock keeps off its branch:
/// what the branch was,
/// what it goes to,
/// the locks that held the write off,
/// and when the commit was held.
pub mod held_commit_record;

/// The change of a held commit put onto the branch as it is now,
/// when that branch moved while the lock stood.
pub mod held_commit_replay;

/// The records a settlement reads before it decides anything about a held commit.
pub mod held_commit_settle_the_intent_of_a_batch;

/// The reference locks that can refuse a held commit's branch write,
/// and whether a settlement may remove one at all.
pub mod held_commit_settle_what_stands_in_the_way;

/// The change of a held batch carried onto the branch as it is now.
pub mod held_commit_settle_carrying_the_change;

/// What a settlement owes after the branch of a held commit moved.
pub mod held_commit_settle_what_the_move_owes;

/// Moving the branch of a held commit once nothing stands in the way,
/// and finishing what the landing owes after the move.
pub mod held_commit_settle;

/// What became of one held commit when a settlement looked at it,
/// and the journal line the service writes about it.
pub mod held_commit_settle_outcomes;

/// What the wrapper says about a commit that a reference lock keeps off its branch.
pub mod held_commit_words;

/// What a landing does when a reference lock keeps its branch where it is,
/// and what it gives back when a batch will never land.
pub mod service_land_hold_a_batch;

/// The commit of a batch a recovery drops,
/// kept on `refs/cli-git/kept/<number>`.
pub mod service_land_kept_commit;

/// What the one landing thread is doing,
/// shared with the threads that talk to waiting clients.
pub mod service_busy;

/// The words a waiting client reads about the write the landing thread is inside.
pub mod service_busy_words_of_a_stuck_write;

/// A withdrawal answered on the connection thread while the landing thread is stuck,
/// and the ceiling that bounds what the record remembers.
pub mod service_busy_withdrawals_beside_a_stuck_write;

/// The answers the landing board gives and the checks on the names it keeps.
pub mod service_busy_answers_and_name_checks;

/// What the files of the commit service's journal are called.
pub mod service_journal_file_names;

/// What the records in the journal say,
/// and which of them a journal may forget.
pub mod service_journal_records_read_from_the_journal;

/// The commit service's journal and its restart decisions.
pub mod service_journal;

/// The text form of a batch intent:
/// written and parsed.
pub mod service_journal_intent_text_and_parse;
