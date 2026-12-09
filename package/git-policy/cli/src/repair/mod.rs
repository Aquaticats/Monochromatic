//! What:
//!  Package-manager and toolchain repair after a worktree is created.
//! Why:
//!  Repair runs after worktree creation and has its own report.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `package_repair_prewarm.rs`:
//!   the hand-over of a new worktree's Cargo build directories to the commit service,
//!   so the add does not wait for the clone that fills them.
//! - `package_repair_cargo_hand_over.rs`:
//!   the hand-over of the filling of a new worktree's build directories to the commit service,
//!   and the one line the add answers for it.
//! - `package_repair_relink_record.rs`:
//!   the record one worktree's relink is queued as,
//!   and the tools it may ask for.
//! - `package_repair_relink_work_item.rs`:
//!   the work item that record becomes,
//!   its object name,
//!   and the add's own directories a relative search path is read from.
//! - `package_repair_relink.rs`:
//!   the hand-over of a new worktree's copied package state to the commit service,
//!   so the add does not wait for pnpm's relink or the toolchain install.
//! - `package_repair_relink_failure.rs`:
//!   why a relink's last try failed,
//!   kept until the record settles or the notice quotes it.
//! - `package_repair_relink_job_worktree_proof.rs`:
//!   what a delayed relink proves about the worktree its record names,
//!   before that record's first tool and before every tool after it.
//! - `package_repair_prewarm_job.rs`:
//!   the service's drain of one filling record:
//!   the workspaces it names,
//!   and whether the worktree is still one this repository registers.
//! - `package_repair_relink_notice.rs`:
//!   where the notice a relink given up on leaves waits,
//!   how it is written,
//!   and the lines a later command in that worktree shows of it.
//! - `package_repair_relink_hand_over.rs`:
//!   the program's own part of a worktree's relink:
//!   the record and its wake,
//!   the line for a record the service took,
//!   and the value the library asks it through.
//! - `package_repair_relink_job.rs`:
//!   the service's relinking of that state:
//!   each tool's own frozen install in the worktree,
//!   run after the add returned.
//!

/// The hand-over of a new worktree's Cargo build directories to the commit service,
/// so the add does not wait for the clone that fills them.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm;

/// The hand-over of the filling of a new worktree's build directories to the commit service,
/// and the one line the add answers for it,
/// which the program's own part of the repair delegates to.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_cargo_hand_over;

/// The service's drain of one filling record:
/// the workspaces it names,
/// and whether the worktree is still one this repository registers.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job;

/// The record one worktree's relink is queued as,
/// and the tools it asks for by name.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_record;

/// The work item that record becomes,
/// its object name,
/// and the add's own directories a relative search path is read from.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_work_item;

/// The hand-over of a new worktree's copied package state to the commit service,
/// so the add does not wait for pnpm's relink or the toolchain install.
#[cfg(target_os = "linux")]
pub mod package_repair_relink;

/// The service's relinking of that state:
/// each tool's own frozen install in the worktree,
/// run after the add returned.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_job;

/// What a delayed relink proves about the worktree its record names,
/// before that record's first tool and before every tool after it.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_job_worktree_proof;

/// Why a relink's last try failed,
/// kept until the record settles or the notice quotes it.
pub mod package_repair_relink_failure;

/// Where the notice a relink given up on leaves waits,
/// how it is written,
/// and the lines a later command in that worktree shows of it.
pub mod package_repair_relink_notice;

/// The program's own part of a worktree's relink:
/// the record and its wake,
/// the line for a record the service took,
/// and the value the library asks it through.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_hand_over;
