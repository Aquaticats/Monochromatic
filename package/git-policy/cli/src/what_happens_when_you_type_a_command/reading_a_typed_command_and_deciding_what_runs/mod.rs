//! The first stop of every command: reads what was typed, then hands it to the real Git, runs one of the other folders, or refuses and says why.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `index_writer_forward.rs`:
//!   running a coordinated forwarded index writer:
//!   the landing lock held while real Git runs as a child.
//! - `index_writer_forward_after_the_run.rs`:
//!   the watch of a branch a commit-adding command may move,
//!   the marks of the rules text,
//!   and the status every ending of a coordinated run answers with.
//! - `index_writer_forward_step.rs`:
//!   that run as a step:
//!   the command,
//!   the second pass over what it left,
//!   and the commands that end a stopped operation.
//! - `kept_reference_command.rs`:
//!   the command that prints the listing,
//!   and the one that runs a pruning when a person asks.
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

/// Plans what a forwarded Git command does:
/// plain forward,
/// settled worktree copy,
/// or index-writer coordination.
pub mod entry_forward_action_planning;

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

/// The steps of a wrapped command beside its guarded stages:
/// escape-hatch record,
/// push failure notices,
/// snapshots,
/// manual push.
pub mod wrapped_command_notices_snapshots_and_manual_push;

/// The `--skip-repo` a `git lfs install` inside a repository runs with,
/// and the notice that says why no hook is needed.
pub mod lfs_install_arguments;

/// One `git lfs install` read from the words after its `install` word,
/// which the rewrite and its notice read once.
mod lfs_install_request;

/// The startup step of a command:
/// isolated merges whose process died,
/// and what an earlier release left behind.
pub mod first_step_of_a_command;

/// The command that prints the listing,
/// and the one that runs a pruning when a person asks.
pub mod kept_reference_command;

/// Running a coordinated forwarded index writer:
///  the landing lock held while real Git runs as a child.
pub mod index_writer_forward;

/// What a coordinated run reads before its command and does after its status.
pub mod index_writer_forward_after_the_run;

/// A coordinated forwarded index writer as a step:
/// the command,
/// the second pass over what it left,
/// and the commands of a finish.
pub mod index_writer_forward_step;
