//! Runs the doctor command:
//! lists the traditional hooks a repository holds and the external hooks its Git configuration defines,
//! explains a git-lfs shim apart from the other hooks,
//! notes the retired settings keys,
//! prints the file-system monitor line and the two sections that follow it,
//! and answers the exit status the hooks give it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `doctor_locating_the_hooks.rs`:
//!   where a repository keeps its hooks,
//!   and the Git questions whose answers say it:
//!   the common directory,
//!   the worktree's own Git directory,
//!   and the directory a configured `core.hooksPath` names.
//!
//! - `doctor_explained_report.rs`:
//!   the four parts of the doctor's standard-error explanation,
//!   and the one byte stream they are assembled into.
//! - `doctor_failure.rs`:
//!   the action for a doctor run that could not examine the repository.
//! - `what_a_short_report_counts.rs`:
//!   the parts of the report a short one only counts.
//! - `doctor.rs`:
//!   the report itself:
//!   the traditional hooks a repository holds,
//!   and the exit status its findings give.
//! - `doctor_service_with_another_home.rs`:
//!   the lines naming a running commit service of this repository
//!   whose home differs from this command's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_the_doctor_command_and_deciding_its_exit_status/index.ts: one `export * from './file'` per module below.
//! ```
/// Where a repository keeps its hooks,
/// and the Git questions whose answers say it.
pub mod doctor_locating_the_hooks;

/// The four parts of the doctor's standard-error explanation,
/// and the one byte stream they are assembled into.
pub mod doctor_explained_report;

/// The action for a doctor run that could not examine the repository.
pub mod doctor_failure;

/// What a short report counts instead of printing.
mod what_a_short_report_counts;

/// `git monochromatic-git-policy-cli doctor`:
/// the traditional hooks a repository holds,
/// which are unsupported.
pub mod doctor;

/// The lines naming a running commit service of this repository the command's own home did not start.
pub(crate) mod doctor_service_with_another_home;
