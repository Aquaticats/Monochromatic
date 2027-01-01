//! The first stop of every command:
//! reads what was typed,
//! then hands it to the real Git,
//! runs one of the other folders,
//! or refuses and says why.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `management_service_repository_selection.rs`:
//!   which repository the service commands (`monochromatic-git-policy-cli service ...`) mean:
//!   the global options name it,
//!   or Git is asked for the Git directory of the current directory.
//!
//! - `the_decision_one_command_ends_in.rs`:
//!   the decision one wrapper invocation ends in.
//!
//! - `kept_reference_command.rs`:
//!   the command that prints the listing,
//!   and the one that runs a pruning when a person asks.
//!
//! - `parked_merge_command.rs`:
//!   the command that lists parked merges,
//!   and the one that takes a parked merge back.
//!
//! - `pull_isolation_options.rs`:
//!   the options of a pull's command line,
//!   cut into the words its fetch takes and the words its merge takes.
//!
//! - `pull_isolation_merge_stated.rs`:
//!   whether a pull is stated to merge,
//!   read from its command line and from Git's own reading of the rebase settings.
//!
//! - `worktree_copy_forward_outcome.rs`:
//!   the words a stopped step is named with,
//!   the repository directories every query of this route reads,
//!   and the plain start of real Git that reports how the run ended.
//!
//! - `worktree_copy_forward_step_runner.rs`:
//!   the runner that starts real Git as a child,
//!   for each step the copy route runs:
//!   the person's own command with the checkout options it needs,
//!   and the ladder's own steps under their ceilings.
//!
//! - `a_typed_removal_and_what_git_leaves_of_it.rs`:
//!   the record written before real Git removes a worktree a person named,
//!   and the ending after Git.
//! - `worktree_copy_forward_linked_worktree_note_questions.rs`:
//!   the Git questions the linked-worktree note asks in the typed worktree.
//! - `worktree_copy_forward_linked_worktree_note.rs`:
//!   the note for an add typed in a linked worktree and the main-checkout command it suggests.
//! - `worktree_copy_forward_settled_run.rs`:
//!   the settled run of one forwarded invocation:
//!   the copy's lifecycle with real Git as its runner,
//!   and how its ending becomes this command's answer.
//!
//! - `worktree_copy_forward_the_name_a_removal_freed.rs`:
//!   what a served invocation answered,
//!   who answered for the name a removal freed,
//!   and the line a folder that no removal of this program left makes the command answer with.
//!
//! - `worktree_removal_already_the_state.rs`:
//!   the answer for a removal whose worktree and registration are gone before Git is started for it.
//!
//! - `worktree_removal_of_a_folder_whose_registration_is_gone.rs`:
//!   the removal of a folder whose `.git` file names a missing entry of this repository's `worktrees` directory,
//!   which Git refuses as no working tree,
//!   and its refusal without a force.
//!
//! - `worktree_copy_forward_the_removal_a_command_serves.rs`:
//!   the two answers a removal asks before Git may take a worktree:
//!   the refusal of a typed removal whose destroy would leave Git work named by nothing,
//!   or take a worktree this repository registers inside the one it names,
//!   and the removal this route performs by destroying a subvolume.
//!
//! - `worktree_copy_forward.rs`:
//!   which forwarded invocations the copy applies to,
//!   and the runs that answer them:
//!   the plain start,
//!   the settled run,
//!   and the removal a subvolume destroy answers.
//!
//! - `entry_rules_text_change_warm.rs`:
//!   after a forwarded command that moves the worktree to other files (`merge`,
//!   `pull`,
//!   `checkout`,
//!   `switch`,
//!   `rebase`,
//!   `reset`) the client compares the text of the forbidden-strings rules files it would load before and after,
//!   and asks the commit service that already runs to compile the new text when it differs.
//!
//! - `entry_run_forwarded_actions.rs`:
//!   finishes a settled forward,
//!   runs Git for an announced query and prints the announcement after its answer,
//!   and writes to the standard streams.
//!
//! - `index_writer_forward_after_the_run.rs`:
//!   the watch of a branch a commit-adding command may move,
//!   the marks of the rules text,
//!   and the status every ending of a coordinated run answers with.
//!
//! - `index_writer_forward_merge_lock_retry.rs`:
//!   running a native merge again when a lock was taken after the wait and the merge changed nothing.
//!
//! - `pull_isolation.rs`:
//!   a pull that merges,
//!   read as its fetch and its merge of `FETCH_HEAD`:
//!   the repository state it is read from,
//!   the fetch it runs,
//!   and the merge it hands on.
//!
//! - `index_writer_forward_stage_corrections.rs`:
//!   the callback that hands an isolated merge's corrections to the commit command's private-index staging.
//!
//! - `index_writer_forward.rs`:
//!   running a coordinated forwarded index writer:
//!   the landing lock held while real Git runs as a child.
//!
//! - `index_writer_forward_step.rs`:
//!   that run as a step:
//!   the command,
//!   the second pass over what it left,
//!   and the commands that end a stopped operation.
//!
//! - `push_stacking_the_command_itself.rs`:
//!   the push a person typed,
//!   run as a child,
//!   and what its ending leaves for an integration.
//!
//! - `push_stacking_the_upstream_record.rs`:
//!   the upstream settings a typed push asked Git to record,
//!   written locally for each published branch without another push.
//!
//! - `push_stacking_a_remote_behind_the_push.rs`:
//!   the repeat of a typed push whose destinations stand behind it,
//!   bounding the repeated push and repeating only refused references.
//!
//! - `the_stacking_of_a_failed_push.rs`:
//!   an explicit push that lost a race,
//!   as a step:
//!   run as a child,
//!   merge in what landed on the remote,
//!   and hand the push of that merge to the top level.
//!
//! - `management_service_settle_earlier_batches_the_sentences.rs`:
//!   the sentences the settling command says:
//!   the way on when a hold stops it,
//!   the program behind that hold,
//!   the condition it is safe under,
//!   and one line for each batch it dealt with.
//!
//! - `management_service_settle_earlier_batches.rs`:
//!   `git monochromatic-git-policy-cli service settle-earlier-batches`:
//!   finishes,
//!   when the person asks,
//!   the batches that the commit service of an earlier release left open for the worktree,
//!   and the note `doctor` adds about them.
//!
//! - `management_service_stop_units_of_removed_worktrees.rs`:
//!   `git monochromatic-git-policy-cli service stop-units-of-removed-worktrees`:
//!   ends,
//!   when the person asks,
//!   the commit service of every worktree that no longer exists,
//!   and the note `doctor` adds about them.
//!
//! - `management_action_notes.rs`:
//!   the notes the doctor's action gains on standard error:
//!   the commit service units of worktrees that no longer exist,
//!   and the batches an earlier release left open for this worktree.
//!
//! - `waiting_for_a_held_commit_to_land_before_a_saved_merge.rs`:
//!   waiting for another program to land a held commit whose lock is gone before a saved merge is made or installed.
//! - `first_step_of_a_command.rs`:
//!   the startup step of a wrapped,
//!   read-only or direct command:
//!   settle an isolated merge whose process died,
//!   stop on a commit journal of the previous executable's format,
//!   and mention commit records an earlier release left behind.
//!
//! - `management_selection.rs`:
//!   the `--policy` selection of a direct `git monochromatic-git-policy-cli check` or `fix`:
//!   the names turned into shipped policies,
//!   and the refusal of a selection that names a policy which is off.
//!
//! - `management_direct_commands.rs`:
//!   the direct commands of the `monochromatic-git-policy-cli` namespace that run in this process (`git monochromatic-git-policy-cli <command> ...`):
//!   their refusals,
//!   the configuration failure text,
//!   and the plan that runs one.
//!
//! - `management_service_stop.rs`:
//!   `git monochromatic-git-policy-cli service stop`:
//!   asks this worktree's commit service to finish what it holds and leave,
//!   says what became of it,
//!   and ends one that is there and does not answer or does not leave.
//!
//! - `deciding_what_a_cli_git_command_does_the_host_sections.rs`:
//!   the doctor's filesystem section,
//!   read from the running system,
//!   and the host sections the executable hands the report.
//!
//! - `deciding_what_a_cli_git_command_does_the_direct_and_service_plans.rs`:
//!   the plans of the service words and of the conversion:
//!   the check of this worktree's commit service,
//!   the settling of the batches an earlier release left open,
//!   the real Git a command that can run without one is given,
//!   and an answer of a route word as this process's action.
//!
//! - `deciding_what_a_cli_git_command_does_the_subvolume_and_doctor_plans.rs`:
//!   the plans of the words that convert a checkout into a btrfs subvolume,
//!   the doctor's report,
//!   and the place a ZFS route word runs in.
//!
//! - `deciding_what_a_cli_git_command_does.rs`:
//!   decide what one `git monochromatic-git-policy-cli ...` invocation does.
//!
//! - `lfs_install_request.rs`:
//!   one `git lfs install` read from the words after its `install` word:
//!   the destination flags it sets,
//!   whether `--manual` is on,
//!   whether the words ask for help,
//!   whether the caller turned `--skip-repo` off,
//!   and the first word pflag refuses.
//!
//! - `lfs_install_arguments.rs`:
//!   the `--skip-repo` the wrapper adds to `git lfs install` inside a repository,
//!   and the notice that says why.
//!
//! - `wrapped_command_notices_snapshots_and_manual_push_the_held_commits.rs`:
//!   the commits a reference lock keeps off their branch:
//!   the settlement the next command of the worktree gives them,
//!   the lines that name them,
//!   and the name Git gives one of them.
//!
//! - `wrapped_command_notices_snapshots_and_manual_push_the_snapshot_and_the_manual_push.rs`:
//!   the snapshot taken before a linked worktree is removed,
//!   the sweep of the shadow pools a gone worktree left,
//!   and the discovery a manual push's scope is read from.
//!
//! - `wrapped_command_notices_snapshots_and_manual_push_git_short_name.rs`:
//!   the commit namer that abbreviates a commit the way Git does at display time.
//! - `wrapped_command_notices_snapshots_and_manual_push.rs`:
//!   the notices a wrapped command shows before it runs,
//!   and the record of an escape-hatch use:
//!   the push failure notices shown before the next command,
//!   and the line that says a discarding form was let through.
//!
//! - `deciding_what_a_wrapped_command_does_the_endings.rs`:
//!   what the lifecycle of one wrapped command ends in:
//!   a forward with the words Git runs,
//!   or a stop with the code and the text the person reads,
//!   and the two builders of a stop.
//!
//! - `deciding_what_a_wrapped_command_does_the_preparation.rs`:
//!   what a wrapped command prepares before its policies run:
//!   its configuration,
//!   the dead transactions recovered first,
//!   the real commit that runs through the transaction,
//!   the recovery a read-only command makes,
//!   and whether a push's own words say it is a dry run.
//!
//! - `deciding_what_a_wrapped_command_does.rs`:
//!   decide what one wrapped Git command does once real Git is known:
//!   forward it,
//!   possibly rewritten,
//!   or stop with policy events or a refusal.
//!
//! - `entry_zfs_slot_commands.rs`:
//!   what one forwarded Git command does when it meets a managed clone's slot:
//!   the refusal of a move,
//!   the pass a prune runs over the wrapper's own records,
//!   and the repair report a repair command prints before Git starts.
//!
//! - `entry_zfs_slot_commands_the_unread_place.rs`:
//!   the refusal of a slot command the wrapper read and could not place:
//!   a removal,
//!   a move or a prune behind a `!` alias whose shell's directory Git never answered.
//!
//! - `entry_forward_action_planning_the_worktree_plans.rs`:
//!   the worktree plans the forward decision reads from a resolved command:
//!   the add the cheap-worktree ladder serves,
//!   the destination any form of an add names,
//!   the plan of a plain remove,
//!   and the worktree and force count a removal names in every form Git accepts.
//!
//! - `entry_forward_outside_a_worktree.rs`:
//!   the slot check and delegated recording outside a checkout.
//! - `entry_forward_action_planning.rs`:
//!   plans what a forwarded Git command does once the wrapper has stripped its own controls:
//!   plain forward,
//!   forward with a settled worktree copy,
//!   or forward under the index-writer coordination.
//!
//! - `entry_push_stacking_and_lfs_upload.rs`:
//!   turns a plain forward of a push into a stacked push or a push that uploads Git LFS objects first,
//!   and adds the warnings and reference-lock notices a forwarded command owes the caller.
//!
//! - `entry_repository_link_stop.rs`:
//!   the stop of an invocation that names the repository through a link to the 860 drive that does not resolve.
//!
//! - `exit_report_written.rs`:
//!   the end of a command that stops without running the caller's request:
//!   its report on standard output and its text on standard error.
//!
//! - `deciding_what_one_git_command_does_a_forwarded_command_is_planned.rs`:
//!   what an invocation that is not a management command does once real Git is known:
//!   the overlay every child is given,
//!   the announced queries,
//!   the facts the shipped checks read,
//!   and the wrapped command's own lifecycle.
//!
//! - `deciding_what_one_git_command_does_the_endings_a_running_command_becomes.rs`:
//!   what a running command's steps end in:
//!   the words every step of a run is driven with,
//!   the action an invocation planned carried out,
//!   and the endings a plain forward,
//!   a settled forward and a broken start answer.
//!
//! - `deciding_what_one_git_command_does.rs`:
//!   decide what one `git` invocation of the native wrapper does.
//!
//! - `deciding_what_one_git_command_does_the_run_and_the_steps_it_drives.rs`:
//!   run one invocation and drive every step it hands up:
//!   the runtime probe and the lock sweep of a person's own command,
//!   the question each step is asked,
//!   and the status the outermost invocation ends with.
//!
//! - `message_when_the_program_panics.rs`:
//!   the panic hook of the executable:
//!   one line naming where an internal error happened,
//!   never its message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_a_typed_command_and_deciding_what_runs/index.ts: one `export * from './file'` per module below.
//! ```
/// The decision one invocation ends in:
///  become Git,
///  or print and exit.
pub mod the_decision_one_command_ends_in;

/// The per-invocation decision the thin executable performs.
pub mod deciding_what_one_git_command_does;

/// What an invocation does once real Git is known,
/// and a forwarded command's lifecycle.
pub mod deciding_what_one_git_command_does_a_forwarded_command_is_planned;

/// What a running command's steps end in,
/// and what a command becomes when it is run.
pub mod deciding_what_one_git_command_does_the_endings_a_running_command_becomes;

/// The run of one invocation and the loop that drives every step it hands up.
pub mod deciding_what_one_git_command_does_the_run_and_the_steps_it_drives;

/// Forwarding and worktree checks in a Git directory without a checkout.
pub(super) mod entry_forward_outside_a_worktree;

/// Plans what a forwarded Git command does:
/// plain forward,
/// settled worktree copy,
/// or index-writer coordination.
pub mod entry_forward_action_planning;

/// The worktree plans a forwarded command's decision reads from the resolved command.
pub mod entry_forward_action_planning_the_worktree_plans;

/// What a forwarded Git command does when it meets a managed clone's slot:
/// the refusal of a move,
/// the pass before a prune,
/// and the repair report a repair command prints.
#[cfg(target_os = "linux")]
pub mod entry_zfs_slot_commands;

/// The refusal of a slot command the wrapper read and could not place,
///  in a file of its own so the slot glue stays under the linter's line limit.
#[cfg(target_os = "linux")]
pub mod entry_zfs_slot_commands_the_unread_place;

/// The stop of an invocation that names the repository through a link to the 860 drive that does not resolve.
pub mod entry_repository_link_stop;

/// Turns a plain forward of a push into a stacked or LFS-uploading push,
/// with the notices a forward owes.
pub mod entry_push_stacking_and_lfs_upload;

/// Runs coordinated and settled forwards and writes to the standard streams.
/// The end of a command that stops without running the caller's request,
/// with its report written as bytes.
pub mod exit_report_written;

pub mod entry_run_forwarded_actions;

/// The ask to compile changed rules text,
/// after a command that moves the worktree.
pub mod entry_rules_text_change_warm;

/// The `git monochromatic-git-policy-cli` decision:
///  help,
///  retired commands,
///  and direct `check`/`fix`.
pub mod deciding_what_a_cli_git_command_does;

/// The doctor's filesystem section,
///  read from the running system.
pub mod deciding_what_a_cli_git_command_does_the_host_sections;

/// The plans of the service words and of the conversion.
pub mod deciding_what_a_cli_git_command_does_the_direct_and_service_plans;

/// The plans of the subvolume conversions,
/// of the doctor's report,
/// and of the ZFS route words.
pub mod deciding_what_a_cli_git_command_does_the_subvolume_and_doctor_plans;

/// The notes the `doctor` decision adds on standard error at its end:
///  the units of worktrees that no longer exist,
///  and the batches an earlier release left open.
pub mod management_action_notes;

/// The direct `monochromatic-git-policy-cli` commands that run in this process,
/// with their refusals.
pub mod management_direct_commands;

/// Which repository the service commands mean.
pub mod management_service_repository_selection;

/// `service settle-earlier-batches`,
/// and the note `doctor` adds about the batches it would settle.
pub mod management_service_settle_earlier_batches;

/// The sentences the settling command says about a hold it stops on,
/// and about each batch.
pub mod management_service_settle_earlier_batches_the_sentences;

/// `service stop`:
/// ask this worktree's commit service to leave,
/// and end one that is there and does not answer or does not leave.
pub mod management_service_stop;

/// `service stop-units-of-removed-worktrees`,
/// and the note `doctor` adds about the units it would stop.
pub mod management_service_stop_units_of_removed_worktrees;

/// The refusal of a direct command whose `--policy` selects a policy that is off.
pub mod management_selection;

/// The executable's panic hook:
///  where an internal error happened,
///  never its message.
pub mod message_when_the_program_panics;

/// The lifecycle of one wrapped Git command,
///  from refusals to forwarding.
pub mod deciding_what_a_wrapped_command_does;

/// What one wrapped command ends in:
///  a forward,
///  or a stop with its code and text.
pub mod deciding_what_a_wrapped_command_does_the_endings;

/// What a wrapped command prepares before its policies run:
///  configuration,
///  recovery,
///  the real commit,
///  and a push's dry-run question.
pub mod deciding_what_a_wrapped_command_does_the_preparation;

/// The commit namer that abbreviates a commit the way Git does at display time.
pub mod wrapped_command_notices_snapshots_and_manual_push_git_short_name;

/// The steps of a wrapped command beside its guarded stages:
/// escape-hatch record,
/// push failure notices,
/// snapshots,
/// manual push.
pub mod wrapped_command_notices_snapshots_and_manual_push;

/// The commits a reference lock keeps off their branch,
/// and the lines that name them.
pub mod wrapped_command_notices_snapshots_and_manual_push_the_held_commits;

/// The snapshot before a removal,
/// the shadow pool sweep,
/// and the manual push's discovery.
pub mod wrapped_command_notices_snapshots_and_manual_push_the_snapshot_and_the_manual_push;

/// The `--skip-repo` a `git lfs install` inside a repository runs with,
/// and the notice that says why no hook is needed.
pub mod lfs_install_arguments;

/// One `git lfs install` read from the words after its `install` word,
/// which the rewrite and its notice read once.
mod lfs_install_request;

/// Waiting for a held commit whose lock is gone to land before a saved merge is made or installed.
pub mod waiting_for_a_held_commit_to_land_before_a_saved_merge;

/// The startup step of a command:
/// isolated merges whose process died,
/// and what an earlier release left behind.
pub mod first_step_of_a_command;

/// The command that prints the listing,
/// and the one that runs a pruning when a person asks.
pub mod kept_reference_command;

/// The listing of parked merges,
/// and taking one back.
pub mod parked_merge_command;

/// What a coordinated run reads before its command and does after its status.
pub mod index_writer_forward_after_the_run;

/// Running a native merge again when a lock was taken after the wait and the merge changed nothing.
pub mod index_writer_forward_merge_lock_retry;

/// The callback that hands an isolated merge's corrections to the commit command's private-index staging.
pub mod index_writer_forward_stage_corrections;

/// Running a coordinated forwarded index writer:
///  the landing lock held while real Git runs as a child.
pub mod index_writer_forward;

/// A coordinated forwarded index writer as a step:
/// the command,
/// the second pass over what it left,
/// and the commands of a finish.
pub mod index_writer_forward_step;

/// The words a stopped step is named with,
/// the repository directories every query of this route reads,
/// and the plain start of real Git that reports how the run ended.
pub mod worktree_copy_forward_outcome;

/// The runner that starts real Git as a child,
/// for each step the copy route runs:
/// the person's own command with the checkout options it needs,
/// and the ladder's own steps under their ceilings.
pub mod worktree_copy_forward_step_runner;

/// The record written before real Git removes a worktree a person named,
/// and the ending after Git.
pub(super) mod a_typed_removal_and_what_git_leaves_of_it;

/// The Git questions the linked-worktree note asks in the typed worktree.
pub(super) mod worktree_copy_forward_linked_worktree_note_questions;

/// The linked-worktree note and suggested main-checkout command.
pub(super) mod worktree_copy_forward_linked_worktree_note;

/// The settled run of one forwarded invocation:
/// the copy's lifecycle with real Git as its runner,
/// and how its ending becomes this command's answer.
pub mod worktree_copy_forward_settled_run;

/// What a served invocation answered,
/// who answered for the name a removal freed,
/// and the line a folder that no removal of this program left makes the command answer with.
#[cfg(unix)]
pub mod worktree_copy_forward_the_name_a_removal_freed;

/// The answer for a removal whose worktree and registration are gone before Git is started for it.
#[cfg(unix)]
pub mod worktree_removal_already_the_state;

/// The removal of a folder whose `.git` file names a missing entry of this repository's `worktrees` directory,
/// and its refusal without a force.
#[cfg(all(unix, target_os = "linux"))]
pub mod worktree_removal_of_a_folder_whose_registration_is_gone;

/// The two answers a removal asks before Git may take a worktree:
/// the refusal of a typed removal whose destroy would leave Git work named by nothing,
/// or take a worktree this repository registers inside the one it names,
/// and the removal this route performs by destroying a subvolume.
#[cfg(all(unix, target_os = "linux"))]
pub mod worktree_copy_forward_the_removal_a_command_serves;

/// Which forwarded invocations the copy applies to,
/// and the runs that answer them:
/// the plain start,
/// the settled run,
/// and the removal a subvolume destroy answers.
pub mod worktree_copy_forward;

/// The options of a pull's command line,
/// cut into the words its fetch takes and the words its merge takes.
pub mod pull_isolation_options;

/// Whether a pull is stated to merge,
/// read from its command line and from Git's own reading of the rebase settings.
pub mod pull_isolation_merge_stated;

/// A pull that merges,
/// read as its fetch and its merge of `FETCH_HEAD`:
/// the repository state it is read from,
/// the fetch it runs,
/// and the merge it hands on.
pub mod pull_isolation;

/// The push a person typed,
/// run as a child,
/// and what its ending leaves for an integration.
pub mod push_stacking_the_command_itself;

/// The upstream settings a typed push asked Git to record,
/// written locally for each published branch without another push.
pub mod push_stacking_the_upstream_record;

/// The repeat of a typed push whose destinations stand behind it,
/// bounded like the other questions put to a remote.
pub mod push_stacking_a_remote_behind_the_push;

/// An explicit push that lost a race,
/// as a step that hands the push of its merge up.
pub mod the_stacking_of_a_failed_push;
