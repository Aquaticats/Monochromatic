//! The repairing of a new worktree package state that the add hands to the commit service instead of waiting for it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `package_repair_cargo_hand_over.rs`:
//!   the hand-over of the filling of a new worktree's build directories to the commit service,
//!   and the one line the add answers for it.
//! - `package_repair_prewarm.rs`:
//!   the hand-over of a new worktree's Cargo build directories to the commit service,
//!   so the add does not wait for the clone that fills them.
//! - `package_repair_prewarm_job.rs`:
//!   the service's filling of those build directories:
//!   clone into a staging directory,
//!   clean the copy,
//!   publish it unless a build got there first.
//! - `package_repair_prewarm_job_filling.rs`:
//!   the answers package repair prewarm job filling holds.
//! - `package_repair_prewarm_job_names.rs`:
//!   the names one filling of a workspace works in,
//! - `package_repair_prewarm_job_staged_state.rs`:
//!   the answers package repair prewarm job staged state holds.
//! - `package_repair_relink.rs`:
//!   the hand-over of a new worktree's copied package state to the commit service,
//!   so the add does not wait for pnpm's relink or the toolchain install.
//! - `package_repair_relink_failure.rs`:
//!   why a relink's last try failed,
//!   kept until the record settles or the notice quotes it.
//! - `package_repair_relink_hand_over.rs`:
//!   the hand-over of a worktree's relink to the commit service,
//!   and the relink the add does when no service takes it.
//! - `package_repair_relink_job.rs`:
//!   the service's relinking of that state:
//!   each tool's own frozen install in the worktree,
//!   run after the add returned.
//! - `package_repair_relink_job_worktree_proof.rs`:
//!   what a delayed relink proves about the worktree its record names,
//!   before that record's first tool and before every tool after it.
//! - `package_repair_relink_notice.rs`:
//!   the notice a relink given up on leaves for the person,
//!   and the lines a later command in that worktree shows of it.
//! - `package_repair_relink_record.rs`:
//!   the record one worktree's relink is queued as,
//!   and the tools it may ask for.
//! - `package_repair_relink_work_item.rs`:
//!   the work item that record becomes,
//!   its object name,
//!   and the add's own directories a relative search path is read from.
//! - `the_git_facts_a_package_repair_is_given.rs`:
//!   the directories of a worktree's tracked manifests,
//!   which a package repair's caller asks Git for before it calls the repair,
//!   and the ask for the repository's common Git directory that the repair makes only where it reads it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repairs_the_service_runs_for_a_new_worktree/index.ts: one `export * from './file'` per module below.
//! ```
/// The hand-over of a new worktree's Cargo build directories to the commit service,
/// so the add does not wait for the clone that fills them.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm;

/// The service's filling of those build directories:
/// clone into a staging directory,
/// clean the copy,
/// publish it unless a build got there first.
#[cfg(target_os = "linux")]
pub mod package_repair_prewarm_job;

/// The record one worktree's relink is queued as,
/// and the tools it may ask for.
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

/// The notice a relink given up on leaves for the person,
/// and the lines a later command in that worktree shows of it.
pub mod package_repair_relink_notice;

/// The hand-over of a worktree's relink to the commit service,
/// and the relink the add does when no service takes it.
#[cfg(target_os = "linux")]
pub mod package_repair_relink_hand_over;

/// The directories of a worktree's tracked manifests,
/// which a package repair's caller asks Git for before it calls the repair,
/// and the ask for the repository's common Git directory that the repair makes only where it reads it.
pub mod the_git_facts_a_package_repair_is_given;
