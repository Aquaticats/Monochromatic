//! What:
//!  Package-manager and toolchain repair after a worktree is created.
//! Why:
//!  Repair runs after worktree creation and has its own report.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `package_repair_prewarm.rs`:
//!   Hand the filling of a new worktree's Cargo build directories to the commit service instead of.
//! - `package_repair_cargo_hand_over.rs`:
//!   The hand-over of the filling of a new worktree's build directories to the commit service,
//!   and the.
//! - `package_repair_relink_failure.rs`:
//!   Why a relink's last try failed,
//!   kept beside the work records until the record settles or the person.
//! - `package_repair_relink_record.rs`
//! - `package_repair_relink_job_worktree_proof.rs`:
//!   What a delayed relink proves about the worktree its record names,
//!   before it starts that record's.
//! - `package_repair_prewarm_job_pause_for_a_removal.rs`:
//!   The pause a filling makes between two folders while a removal of its worktree waits.
//! - `package_repair_prewarm_job.rs`:
//!   Fill the Cargo build directories a new worktree's record asks for,
//!   inside the commit service,
//!   after.
//! - `package_repair_relink_notice.rs`:
//!   The notice a relink leaves for the person when the commit service gives the record up,
//!   and the.
//! - `package_repair_relink_work_item.rs`
//! - `package_repair_relink_claim.rs`:
//!   The claim this command holds on one worktree's relink while its own run is going.
//! - `package_repair_relink_hand_over_on_the_runtime.rs`:
//!   The hand-over's record and wake,
//!   the runtime wait for the service's claim,
//!   and the jobs that finish the record.
//! - `package_repair_relink.rs`:
//!   Hand the relinking of a new worktree's copied package state to the commit service instead of.
//! - `worktree_packages_follow_the_lock_a_merge_brought.rs`:
//!   the relink a merge hands the commit service when it moves `pnpm-lock.yaml`,
//!   and the stale-packages line when no service can take it.
//! - `package_repair_relink_hand_over.rs`
//! - `package_repair_relink_job.rs`:
//!   Relink the copied package state of a new worktree inside the commit service,
//!   after the add that.
//! - `the_git_facts_a_package_repair_is_given.rs`:
//!   the directories of a worktree's tracked manifests,
//!   which a package repair's caller asks Git for before it calls the repair,
//!   and the ask for the repository's common Git directory that the repair makes only where it reads it.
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

/// The pause a filling makes between two folders while a removal of its worktree waits,
/// and the bound at which it goes back to the queue.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_prewarm_job_pause_for_a_removal;

/// The record one worktree's relink is queued as,
/// and the tools it asks for by name.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_record;

/// The work item that record becomes,
/// its object name,
/// and the add's own directories a relative search path is read from.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_work_item;

/// The claim this command holds on one worktree's relink while its own run is going.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_relink_claim;

/// The hand-over's record and wake,
/// the runtime wait for the service's claim,
/// and the jobs that finish the record.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_relink_hand_over_on_the_runtime;

/// The hand-over of a new worktree's copied package state to the commit service,
/// so the add does not wait for pnpm's relink or the toolchain install.
#[cfg(target_os = "linux")]
pub mod package_repair_relink;

/// The relink a merge hands the commit service when it moves `pnpm-lock.yaml`,
/// and the stale-packages line when no service can take it.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_packages_follow_the_lock_a_merge_brought;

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

/// The directories of a worktree's tracked manifests,
/// which a package repair's caller asks Git for before it calls the repair,
/// and the ask for the repository's common Git directory that the repair makes only where it reads it.
pub mod the_git_facts_a_package_repair_is_given;
