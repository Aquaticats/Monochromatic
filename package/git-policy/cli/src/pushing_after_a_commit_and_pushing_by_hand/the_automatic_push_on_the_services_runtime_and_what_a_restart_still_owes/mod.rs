//! Runs the automatic push the wrapper makes after a commit as work of the commit service's runtime,
//! from the first attempt and the reconcile of a push the remote already moved to the move of the branch after it,
//! and holds what a service whose transport settings are gone says and what a restart reads back from its journal.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `waiting_for_the_install_mark_before_a_fast_forward.rs`:
//!   taking the worktree's install mark for a fast-forward,
//!   waiting bounded off the runtime's workers for a live merge installing there.
//! - `auto_push_fast_forward_recorded.rs`:
//!   the record of a fast-forward of the pushed branch,
//!   and its settling.
//! - `auto_push_reconcile_branch_advance.rs`:
//!   when the local branch may move after the merge was pushed,
//!   and the record that settles a move left half done.
//! - `auto_push_waiting_for_the_merge_push.rs`:
//!   the merge a handed-up push publishes and the words it carries.
//! - `auto_push_reconcile_pushed_branch_advance.rs`:
//!   moving the pushed branch wherever it is checked out or by its ref alone,
//!   and refusing a branch another worktree is rebasing or bisecting.
//! - `auto_push_reconcile_branch_report.rs`:
//!   the words of that move,
//!   every ending said in one place.
//! - `auto_push_reconcile_run_state.rs`:
//!   the state one reconcile run carries from its first attempt to the merge push it waits for.
//! - `auto_push_reconcile_another_name_decision.rs`:
//!   the refusal of a reconcile when the destination is a branch name the branch does not follow
//!   and its history does not show it ever had that remote branch.
//! - `auto_push_reconcile_run.rs`:
//!   one reconcile run of a rejected push,
//!   answered step by step.
//! - `auto_push_reconcile_awaiting.rs`:
//!   the reconcile run and its merge push,
//!   awaited by a task of the runtime.
//! - `deciding_what_a_push_would_send.rs`:
//!   everything a push decides before Git sends anything,
//!   for the push itself and for the words about one that cannot be made.
//! - `auto_push_awaiting.rs`:
//!   the same automatic push as a task of the runtime,
//!   and the plain-thread face that enters the runtime for it.
//! - `auto_push_reconcile.rs`:
//!   publishing a landed commit that a moved remote branch rejected:
//!   the merge is made from objects alone and pushed.
//! - `push_without_its_transport.rs`:
//!   the words a service push stops with when the transport settings of the command that asked for it are gone,
//!   with the one command that pushes the branch instead.
//! - `service_journal_restored_at_start.rs`:
//!   the plan of the pushes waiting for a new try and the repositories an earlier service was woken for,
//!   read at a service's start on a thread of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes/index.ts: one `export * from './file'` per module below.
//! ```
/// One reconcile run of a rejected push,
/// answered step by step.
/// Moving the pushed branch wherever it is checked out or by its ref alone,
/// and refusing a branch another worktree is rebasing or bisecting.
pub mod auto_push_reconcile_pushed_branch_advance;

/// The words of that move,
/// every ending said in one place.
pub mod auto_push_reconcile_branch_report;

/// The state one reconcile run carries from its first attempt to the merge push it waits for.
pub mod auto_push_reconcile_run_state;

/// The refusal of a reconcile when the destination is a branch name the branch does not follow
/// and its history does not show it ever had that remote branch.
pub mod auto_push_reconcile_another_name_decision;

/// One reconcile run of a rejected push,
/// answered step by step.
pub mod auto_push_reconcile_run;

/// Publishing a landed commit that a moved remote branch rejected:
/// the merge is made from objects alone and pushed.
pub mod auto_push_reconcile;

/// The reconcile loop and its merge push,
/// awaited by a task of the runtime,
/// which is the one body of those decisions.
pub mod auto_push_reconcile_awaiting;

/// Taking the worktree's install mark for a fast-forward,
/// and waiting bounded off the runtime's workers for a live merge installing there.
pub mod waiting_for_the_install_mark_before_a_fast_forward;

/// When the local branch may move after the merge was pushed,
/// and the record that settles a move left half done.
pub mod auto_push_reconcile_branch_advance;

/// Everything a push decides before Git sends anything.
pub mod deciding_what_a_push_would_send;

/// The same automatic push as a task of the runtime.
/// The merge a handed-up push publishes and the words it carries.
pub mod auto_push_waiting_for_the_merge_push;

/// The record of a fast-forward of the pushed branch,
/// and its settling.
pub mod auto_push_fast_forward_recorded;

pub mod auto_push_awaiting;

/// The words a service push stops with when the transport settings of the command that asked for it are gone,
/// with the one command that pushes the branch instead.
pub mod push_without_its_transport;

/// The plan of the pushes waiting for a new try and the repositories an earlier service was woken for,
/// read at a service's start on a thread of its own.
pub mod service_journal_restored_at_start;
