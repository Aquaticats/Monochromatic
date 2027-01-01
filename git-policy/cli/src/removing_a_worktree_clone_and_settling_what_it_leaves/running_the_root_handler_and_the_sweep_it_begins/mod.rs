//! Runs the root handler's work:
//! the one command line that reads its arguments as a mode and answers with that mode's exit status,
//! the mode ZED's own start runs and the mode the boot unit runs after its checks,
//! one whole sweep over every clone child of the pinned parent,
//! one clone's turn with its claim and its receipt,
//! and the unmount arm of that turn.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `sweep_unmount_already_happened.rs`:
//!   the answer to an unmount request whose clone is already unmounted.
//! - `a_plan_that_proves_an_unmounted_clone.rs`:
//!   whether the account's own plan proves this clone's unmount for root.
//! - `sweep_unmount_request_may_be_answered.rs`:
//!   whether one durable unmount request's command still waits or a destruction plan names it.
//! - `sweep_unmount_under_the_claim_end_record.rs`:
//!   the end of a slot's record after an unmount this handler finished.
//! - `sweep_unmount_under_the_claim_turn_slot_record_state.rs`:
//!   the previous done receipt and the host mount table read for a clone whose slot identity record is absent.
//! - `sweep_unmount_under_the_claim_turn.rs`:
//!   the unmount turn once a clone's slot is claimed.
//! - `sweep_unmount_under_the_claim.rs`:
//!   the unmount arm of one clone's turn,
//!   once its slot is claimed.
//! - `sweep_one_clone.rs`:
//!   one clone's whole turn of the sweep.
//! - `sweep_run.rs`:
//!   one whole sweep run and the lines it reports.
//! - `enumerating_clones_with_the_current_mounts.rs`:
//!   a fresh mount table and one enumeration per pass.
//! - `attaching_sweep_mode.rs`:
//!   the default invocation's sweep,
//!   which step 8 builds.
//! - `boot_reconcile_mode.rs`:
//!   the boot unit's reconciliation,
//!   which step 6 begins.
//! - `which_history_events_reach_the_sweep.rs`:
//!   the decision before a delivery opens the ZFS device.
//! - `handler_mode_dispatch_the_modes_the_dispatch_runs.rs`:
//!   the modes one dispatch runs behind the compatibility gate,
//!   and the gate's line around each answer.
//! - `handler_mode_dispatch.rs`:
//!   the command line,
//!   the exit statuses and the lines each mode writes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exit(worktreeCloneMountHandler.run(words));
//! ```
/// The answer to a request whose clone is already unmounted.
mod sweep_unmount_already_happened;

/// Whether the account's own plan proves this clone's unmount for root.
pub(super) mod a_plan_that_proves_an_unmounted_clone;

/// Whether one durable unmount request may be answered.
pub mod sweep_unmount_request_may_be_answered;

/// The unmount turn once a clone's slot is claimed.
/// The end of a slot's record after an unmount this handler finished.
pub mod sweep_unmount_under_the_claim_end_record;

/// The previous done receipt and the host mount table read for a clone whose slot identity record is absent.
pub mod sweep_unmount_under_the_claim_turn_slot_record_state;

pub mod sweep_unmount_under_the_claim_turn;

/// The unmount arm of one clone's turn,
/// once its slot is claimed.
pub mod sweep_unmount_under_the_claim;

/// A complete pass through the clones with a fresh mount table.
mod enumerating_clones_with_the_current_mounts;

/// The default invocation:
/// the clone-mount sweep.
pub mod attaching_sweep_mode;

/// One clone's whole turn of the sweep.
pub mod sweep_one_clone;

/// One whole sweep run and the lines it reports.
pub mod sweep_run;

/// The boot unit's reconciliation.
pub mod boot_reconcile_mode;

/// Choose which history events to pass to the compatibility check.
mod which_history_events_reach_the_sweep;

/// The modes one dispatch runs behind the compatibility gate.
mod handler_mode_dispatch_the_modes_the_dispatch_runs;

/// The command line and the statuses.
pub mod handler_mode_dispatch;

/// The command line,
/// the two statuses and the refusal a root-mode misuse answers.
pub use handler_mode_dispatch::{
    EXIT_DONE,
    EXIT_REFUSED,
    refuse_root_mode_misuse,
    run,
};
