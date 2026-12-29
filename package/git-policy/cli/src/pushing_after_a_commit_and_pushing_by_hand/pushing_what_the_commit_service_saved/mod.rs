//! Pushes a landed commit in the background,
//! retries,
//! and merges when someone else pushed first.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `auto_push_destination_config_values.rs`:
//!   the last and every value of a configuration key,
//!   as either settings listing face reads them.
//! - `auto_push_destination_settings.rs`:
//!   the settings that decide where one branch is pushed,
//!   read from one listing of the configuration.
//! - `auto_push_destination_by_followed_branch.rs`:
//!   the `simple` push skip for a branch following another name on an unchosen remote,
//!   and its note.
//! - `auto_push_destination_by_push_default.rs`:
//!   the ref `push.default` sends one branch to,
//!   or the note that says why Git sends it nowhere.
//! - `auto_push_reconcile_merge_commit_answer_ceilings.rs`:
//!   the largest answer one command of the second pass may print,
//!   and the ceiling each command is bounded by.
//! - `file_name_of_one_branch.rs`:
//!   the per-branch file name of the push failure notice:
//!   a reversible,
//!   flat,
//!   case-safe key,
//!   and the hash that shortens a key too long for a file name.
//! - `held_push_commit_on_the_remote.rs`:
//!   whether Git's own record of a branch's remote says a held push's commit has reached it.
//! - `log_of_push_trigger_decisions.rs`:
//!   the record of each decision of the push trigger:
//!   handed over,
//!   or declined with its reason.
//! - `auto_push_trigger_watched_branch.rs`:
//!   the branch a command started on,
//!   watched before it runs:
//!   where it pointed and the tip it held.
//! - `auto_push_trigger_ahead_of_upstream.rs`:
//!   the checks that say whether the moved branch grew ahead of its upstream,
//!   with the walk over the commit parents and the decline a check answers with.
//! - `paths_a_dirty_worktree_holds.rs`:
//!   the paths of a dirty worktree and of a fast-forward,
//!   and their overlap.
//! - `push_failure_notice_claimed_by_one_command.rs`:
//!   the name a command holds a notice's record under while it shows it,
//!   and who may take one over.
//! - `push_failure_notice_machine_output.rs`:
//!   whether a command's output is read by a program,
//!   so that no failure notice is shown to it.
//! - `push_failure_notice_record_text.rs`:
//!   what a record's text is:
//!   its first line,
//!   the field lines that name its branch and its commit,
//!   the name it is kept under,
//!   the words it carries,
//!   and their cleaning.
//! - `push_failure_notice_cleared_after_a_push.rs`:
//!   the records a push of a branch makes no longer true,
//!   and the step that removes them once such a push succeeded.
//! - `push_failure_notice_record_parsed.rs`:
//!   a record read back:
//!   the kind its first line names,
//!   the branch,
//!   the commit,
//!   and the words after them.
//! - `push_failure_notice_reports.rs`:
//!   the record of what a push that succeeded did,
//!   and the name it is kept under.
//! - `push_failure_notice_shown_then_removed.rs`:
//!   one record of a failed push as a command holds it,
//!   with the step that shows it and removes it.
//! - `push_failure_notice_worktrees.rs`:
//!   which worktree a record belongs to:
//!   the branch each worktree has checked out,
//!   the rule that says a record is the asking worktree's,
//!   and the way a commit is named for the person.
//! - `push_held_back_by_a_blocked_commit.rs`:
//!   where the automatic push stops when a post-commit gate kept one of a branch's commits local,
//!   and the decision a verdict makes.
//! - `blocked_commit_lines.rs`:
//!   the lines a command prints about a branch the automatic push stops short of.
//! - `push_record_of_a_moved_branch.rs`:
//!   the push record a command that moves a branch leaves,
//!   and the hand-off that wakes the service to run it with that command's programs.
//! - `handing_a_push_to_the_commit_service.rs`:
//!   the push a merge,
//!   pull,
//!   cherry-pick,
//!   revert or am hands to the service when it leaves the branch ahead of its upstream.
//! - `push_retry_cause_line.rs`:
//!   the first of Git's own lines that gives a reason for a push's failure.
//! - `push_retry_pauses.rs`:
//!   the pause before each new try of a push the service stopped or that failed.
//! - `push_retry_failure.rs`:
//!   what a failed push's own words mean for that retry:
//!   whether the failure is final,
//!   how many tries the one counted cause gets,
//!   and the words the person reads.
//! - `push_retry_store_plan_record.rs`:
//!   the record a retry plan is kept as:
//!   its version and the JSON that reads back as the plan.
//! - `push_retry_store_loaded.rs`:
//!   reading every plan a service instance's journal holds,
//!   one plan per branch and whether something could not be read.
//! - `push_retry_waiting_branches.rs`:
//!   the shapes one round of retries is handed:
//!   a branch waiting,
//!   the tries due again,
//!   and the change a worker asks of the plan.
//! - `retry_plans_on_disk.rs`:
//!   the retry plan on disk,
//!   in the service instance's journal,
//!   so that a restarted service keeps trying the pushes it was trying.
//! - `retrying_a_stopped_push.rs`:
//!   the service's own retry of a push it stopped or that failed:
//!   the list of branches waiting for a new try,
//!   and what a start rebuilds it from.
//! - `push_retry_changes_applied.rs`:
//!   what the workers of a round asked,
//!   applied to the list the service loop reads.
//! - `service_handoff_push_notices.rs`:
//!   what a command says about the pushes this worktree holds.
//! - `queued_push_service_answer.rs`:
//!   the answer a queued push gives when no claim decides:
//!   whether a service process of this worktree runs,
//!   or what the wake answered.
//! - `service_handoff_queued_push_notices.rs`:
//!   what a command says about the pushes this worktree queued and no service has claimed.
//! - `what_configured_refspecs_make_of_a_branch.rs`:
//!   the reading of a configured push refspec and the judgement of what the refspecs make of one branch.
//! - `auto_push_destination_by_refspecs.rs`:
//!   where the configured push refspecs send one branch,
//!   judged from one answer about the local refs.
//! - `where_a_plain_push_would_send_a_branch.rs`:
//!   where a plain `git push` of one named branch goes,
//!   from the configuration and the local refs.
//! - `push_address_that_cannot_be_a_remote.rs`:
//!   the reading that ends the plan of a push address this release asks no later try of,
//!   a name below the worktree among them,
//!   and the journal line that says a plan ended for it.
//! - `words_and_limits_of_a_reconcile.rs`:
//!   what a reconcile of a rejected push shares:
//!   the line prefixes,
//!   the attempt limit,
//!   the stale-rejection test and the small Git queries.
//! - `auto_push_reconcile_another_name.rs`:
//!   whether a branch pushed to a name it does not follow may reconcile with that remote branch,
//!   and the notice when it may not.
//! - `auto_push_reconcile_branch_move.rs`:
//!   the step that moves the branch to the published merge,
//!   with the window a command's own `git switch` opens in it
//!   and the refusal Git answers with.
//! - `auto_push_reconcile_plan.rs`:
//!   what one reconcile run integrates,
//!   where it publishes,
//!   how it words itself and how it ended,
//!   so the loop and the entry that reaches it read one plan.
//! - `blocked_commit_questions.rs`:
//!   the questions about a repository's history that decide where the automatic push stops,
//!   in the faces that ask them.
//! - `matching_push_delivered_the_recorded_branch.rs`:
//!   whether a push Git reported as failed published the recorded branch all the same,
//!   which `push.default=matching` makes possible by carrying every branch the remote has in one push.
//! - `push_held_back_by_a_blocked_commit_awaiting.rs`:
//!   where the push of one branch stops when its questions go to a Git awaited on the runtime,
//!   which is the decision of `push_held_back_by_a_blocked_commit.rs` with its waits as tasks of the runtime.
//! - `pushing_a_landed_commit.rs`:
//!   the plan and the words of a post-commit auto-push:
//!   the push argv,
//!   the surfaced output and the failure reporting.
//! - `push_failure_notice_words.rs`:
//!   the words a found record becomes:
//!   the text of a failed push,
//!   of a push the service did not make,
//!   and of one lost with its worktree.
//! - `notice_of_a_failed_push_on_another_remote_branch.rs`:
//!   what a failed push record becomes when a remote-tracking reference holds its commit:
//!   silent on its own destination or a branch gone with its worktree's work landed,
//!   and a notice naming the other remote branch otherwise.
//! - `push_tracking_ref_repair.rs`:
//!   the remote-tracking reference a successful push delivered,
//!   brought up to date when Git could not write it.
//! - `record_of_a_failed_backup_push.rs`:
//!   the record of a failed backup push and the rule for when a wrapper command shows it.
//! - `push_failure_notices_shown_by_a_command.rs`:
//!   the failure notices one command shows from its worktree's notice folders.
//! - `the_merge_commit_of_a_reconcile.rs`:
//!   the merge commit of a reconcile,
//!   built in the object store without a worktree or an index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pushing_what_the_commit_service_saved/index.ts: one `export * from './file'` per module below.
//! ```
/// The push record a command that moves a branch leaves,
/// and the hand-off that wakes the service to run it with that command's programs.
pub mod push_record_of_a_moved_branch;

/// What a command says about the pushes this worktree holds.
pub mod service_handoff_push_notices;

/// The answer a queued push gives when no claim decides:
/// whether a service process of this worktree runs,
/// or what the wake answered.
mod queued_push_service_answer;

/// What a command says about the pushes this worktree queued and no service has claimed.
pub mod service_handoff_queued_push_notices;

/// Whether Git's own record of a branch's remote says a held push's commit has reached it.
pub mod held_push_commit_on_the_remote;

/// The remote-tracking reference a successful push delivered,
/// brought up to date when Git could not write it.
pub mod push_tracking_ref_repair;

/// The pause before each new try of a push the service stopped or that failed.
pub mod push_retry_pauses;

/// The shapes one round of retries is handed:
/// a branch waiting,
/// the tries due again,
/// and the change a worker asks of the plan.
pub mod push_retry_waiting_branches;

/// The service's own retry of a push it stopped or that failed:
/// the list of branches waiting for a new try,
/// and what a start rebuilds it from.
pub mod retrying_a_stopped_push;

/// What the workers of a round asked,
/// applied to the list the service loop reads.
pub mod push_retry_changes_applied;

/// What a failed push's own words mean for that retry:
/// whether the failure is final,
/// how many tries the one counted cause gets,
/// and the words the person reads.
pub mod push_retry_failure;

/// What:
///  The reading that ends the plan of a push address this release asks no later try of,
///  and the journal line that says that plan ended.
pub mod push_address_that_cannot_be_a_remote;

/// The first of Git's own lines that gives a reason for a push's failure.
pub mod push_retry_cause_line;

/// The record a retry plan is kept as:
/// its version and the JSON that reads back as the plan.
pub mod push_retry_store_plan_record;

/// Reading every plan a service instance's journal holds,
/// one plan per branch and whether something could not be read.
pub mod push_retry_store_loaded;

/// The retry plan on disk,
/// in the service instance's journal,
/// so that a restarted service keeps trying the pushes it was trying.
pub mod retry_plans_on_disk;

/// The per-branch file name of the push failure notice:
/// a reversible,
/// flat,
/// case-safe key.
pub mod file_name_of_one_branch;

/// The last and every value of a configuration key,
/// as either settings listing face reads them.
pub mod auto_push_destination_config_values;

/// The settings that decide where one branch is pushed,
/// read from one listing of the configuration.
pub mod auto_push_destination_settings;

/// The `simple` push skip for a branch following another name on an unchosen remote,
/// and its note.
pub mod auto_push_destination_by_followed_branch;

/// The ref `push.default` sends one branch to,
/// or the note that says why Git sends it nowhere.
pub mod auto_push_destination_by_push_default;

/// Where the configured push refspecs send one branch,
/// judged from one answer about the local refs.
pub mod auto_push_destination_by_refspecs;

/// Where a plain `git push` of one named branch goes,
/// from the configuration and the local refs.
pub mod where_a_plain_push_would_send_a_branch;

/// The branch a command started on,
/// watched before it runs:
/// where it pointed and the tip it held.
#[cfg(unix)]
pub mod auto_push_trigger_watched_branch;

/// The checks that say whether the moved branch grew ahead of its upstream,
/// with the walk over the commit parents and the decline a check answers with.
#[cfg(unix)]
pub mod auto_push_trigger_ahead_of_upstream;

/// The push a merge,
/// pull,
/// cherry-pick,
/// revert or am hands to the service when it leaves the branch ahead of its upstream.
#[cfg(unix)]
pub mod handing_a_push_to_the_commit_service;

/// The record of each decision of the push trigger:
/// handed over,
/// or declined with its reason.
pub mod log_of_push_trigger_decisions;

/// What one reconcile run integrates,
/// where it publishes,
/// how it words itself and how it ended,
/// so the loop and the entry that reaches it read one plan.
pub mod auto_push_reconcile_plan;

/// What a reconcile of a rejected push shares:
/// the line prefixes,
/// the attempt limit,
/// the stale-rejection test and the small Git queries.
pub mod words_and_limits_of_a_reconcile;

/// The largest answer one command of the second pass may print,
/// and the ceiling each command is bounded by.
pub mod auto_push_reconcile_merge_commit_answer_ceilings;

/// Whether an automatic push of a branch to a name it does not follow may reconcile with that remote branch,
/// and the notice when it may not.
pub mod auto_push_reconcile_another_name;

/// The merge commit of a reconcile,
/// built in the object store without a worktree or an index.
pub mod the_merge_commit_of_a_reconcile;

/// The step that moves the branch to the published merge,
/// with the window a command's own `git switch` opens in it
/// and the refusal Git answers with.
pub mod auto_push_reconcile_branch_move;

/// The reading of a configured push refspec and the judgement of what the refspecs make of one branch.
pub mod what_configured_refspecs_make_of_a_branch;

/// The paths of a dirty worktree and of a fast-forward,
/// and their overlap.
pub mod paths_a_dirty_worktree_holds;

/// Post-commit auto-push of a landed commit:
/// the push argv,
/// the surfaced output and the failure reporting.
pub mod pushing_a_landed_commit;

/// Whether a push Git reported as failed published the recorded branch all the same,
/// which `push.default=matching` makes possible by carrying every branch the remote has in one push.
pub mod matching_push_delivered_the_recorded_branch;

/// Where the automatic push stops when a post-commit gate kept one of a branch's commits local,
/// and the decision a verdict makes.
pub mod push_held_back_by_a_blocked_commit;

/// Where the push of one branch stops when its questions go to a Git awaited on the runtime,
/// which is the decision of the synchronous face with its waits as tasks of the runtime.
pub mod push_held_back_by_a_blocked_commit_awaiting;

/// The lines a command prints about a branch the automatic push stops short of.
pub mod blocked_commit_lines;

/// The questions about a repository's history that decide where the automatic push stops,
/// in the faces that ask them.
pub mod blocked_commit_questions;

/// Whether a command's output is read by a program,
/// so that no failure notice is shown to it.
pub mod push_failure_notice_machine_output;

/// What a failed push record becomes when a remote-tracking reference holds its commit.
mod notice_of_a_failed_push_on_another_remote_branch;

/// The record of a failed backup push and the rule for when a wrapper command shows it.
pub mod record_of_a_failed_backup_push;

/// The failure notices one command shows from its worktree's notice folders.
pub mod push_failure_notices_shown_by_a_command;

/// A record read back:
/// the kind its first line names,
/// the branch,
/// the commit,
/// and the words after them.
pub mod push_failure_notice_record_parsed;

/// One record of a failed push as a command holds it,
/// with the step that shows it and removes it.
pub mod push_failure_notice_shown_then_removed;

/// What a record's text is:
/// its first line,
/// the field lines that name its branch and its commit,
/// the name it is kept under,
/// the words it carries,
/// and their cleaning.
pub mod push_failure_notice_record_text;

/// Which worktree a record belongs to:
/// the branch each worktree has checked out,
/// the rule that says a record is the asking worktree's,
/// and the way a commit is named for the person.
pub mod push_failure_notice_worktrees;

/// The records a push of a branch makes no longer true,
/// and the step that removes them once such a push succeeded.
pub mod push_failure_notice_cleared_after_a_push;

/// The name a command holds a notice's record under while it shows it,
/// and who may take one over.
pub mod push_failure_notice_claimed_by_one_command;

/// The words a found record becomes:
/// the text of a failed push,
/// of a push the service did not make,
/// and of one lost with its worktree.
pub mod push_failure_notice_words;

/// The record of what a push that succeeded did,
/// and the name it is kept under.
pub mod push_failure_notice_reports;
