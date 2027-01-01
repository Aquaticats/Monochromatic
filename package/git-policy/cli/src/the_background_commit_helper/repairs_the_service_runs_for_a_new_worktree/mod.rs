//! What:
//!  Package-manager and toolchain repair after a worktree is created.
//! Why:
//!  Repair runs after worktree creation and has its own report.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `package_repair_relink_failure.rs`:
//!   Why a relink's last try failed,
//!   kept beside the work records until the record settles or the person.
//! - `package_repair_relink_record.rs`
//! - `package_repair_relink_job_worktree_proof.rs`:
//!   What a delayed relink proves about the worktree its record names,
//!   before it starts that record's.
//! - `package_repair_relink_notice.rs`:
//!   The notice a relink leaves for the person when the commit service gives the record up,
//!   and the.
//! - `package_repair_relink_work_item.rs`
//! - `package_repair_relink_claim.rs`:
//!   The claim this command holds on one worktree's relink while its own run is going.
//! - `package_repair_relink_install_hand_over.rs`:
//!   Write one new worktree's install record and wake its commit service.
//! - `package_repair_relink_hand_over_on_the_runtime.rs`:
//!   The hand-over's record and wake,
//!   the runtime wait for the service's claim,
//!   and the jobs that finish the record.
//! - `package_repair_relink.rs`:
//!   Hand the relinking of a new worktree's copied package state to the commit service instead of.
//! - `package_repair_relink_hand_over.rs`:
//!   The program's own part of one repair:
//!   the relink record and wake.
//! - `package_repair_relink_chromapm_install.rs`:
//!   Hand a new worktree to chromapm once,
//!   from the commit service.
//! - `package_repair_relink_job.rs`:
//!   Relink the copied package state of a new worktree inside the commit service,
//!   after the add that.
//! - `package_repair_relink_new_worktree_hand_over.rs`:
//!   Hand one new worktree's packages to chromapm once,
//!   from either way an add finishes,
//!   and say nothing in a folder without a chromapm plan.
//! - `worktree_packages_follow_the_lock_a_merge_brought.rs`:
//!   the relink a merge hands the commit service when it moves `pnpm-lock.yaml`,
//!   and the stale-packages line when no service can take it.
//!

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

/// Write one new worktree's install record and wake its commit service.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_relink_install_hand_over;

/// The hand-over's record and wake,
/// the runtime wait for the service's claim,
/// and the jobs that finish the record.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_relink_hand_over_on_the_runtime;

/// Hand the relinking of a new worktree's copied package state to the commit service.
#[cfg(target_os = "linux")]
pub mod package_repair_relink;

/// The program's own part of one repair:
/// the relink record and wake.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_hand_over;

/// The relink a merge hands the commit service when it moves `pnpm-lock.yaml`,
/// and the stale-packages line when no service can take it.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_packages_follow_the_lock_a_merge_brought;

/// Hand a new worktree to chromapm once,
/// from the commit service.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_relink_chromapm_install;

/// The service's relinking of that state:
/// each tool's own frozen install in the worktree,
/// run after the add returned.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_job;

/// Hand one new worktree's packages to chromapm once,
/// from either way an add finishes.
#[cfg(target_os = "linux")]
pub(crate) mod package_repair_relink_new_worktree_hand_over;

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

/// The ask for the repository's common Git directory that the repair makes only where it reads it.
#[cfg(test)]
pub mod the_git_facts_a_package_repair_is_given;
