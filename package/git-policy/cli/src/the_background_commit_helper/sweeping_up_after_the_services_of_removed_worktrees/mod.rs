//! Sweeps up after the commit services of worktrees that are gone:
//! the journal folder and the entries of a stopped instance with what of them a person may still want,
//! the survey that sorts instances by whether their unit or their worktree is still there,
//! and the ending of a gone worktree's service through the note it left.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_files_of_a_stopped_instance_journal_entries.rs`:
//!   the entries of a stopped instance's journal,
//!   what each name in it says about keeping the journal,
//!   and what the notes of its claim watch say about the repositories they name.
//! - `service_journal_removal_of_what_was_judged.rs`:
//!   the removal of a journal that takes only what was listed before it was judged.
//! - `service_files_of_a_stopped_instance.rs`:
//!   what a stopped instance's journal comes to:
//!   the records of the batches that landed,
//!   and the work a person may still want in it.
//! - `service_instances_with_units_and_their_survey.rs`:
//!   which instances have a service or a journal,
//!   and the survey that sorts them by whether their worktree is gone.
//! - `service_state_cleaning_place.rs`:
//!   where the walk of the cleaning over the journal folders stands.
//! - `service_state_cleaning_questions.rs`:
//!   what a pass asks about one folder and its worktree.
//! - `service_state_cleaning_pass.rs`:
//!   one pass of that walk:
//!   which folders go,
//!   which stay and why.
//! - `service_state_cleaning_task.rs`:
//!   the task of a serving service that runs the passes.
//! - `service_units_of_removed_worktrees.rs`:
//!   the commit services of worktrees that no longer exist:
//!   which worktree a service belongs to,
//!   whether it is gone,
//!   and the ending of its service through the record it left.
//! - `service_stop_units_pass.rs`:
//!   the daily pass of the service's upkeep that runs the sweep under one account-wide hold.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sweeping_up_after_the_services_of_removed_worktrees/index.ts: one `export * from './file'` per module below.
//! ```
/// The files an instance of the commit service keeps between runs:
/// the note beside its socket,
/// the note and socket file that say it has units,
/// and the journal that remembers its batches.
pub mod service_files_of_a_stopped_instance;

/// The entries of a stopped instance's journal,
/// and what each name in it says about keeping the journal.
pub mod service_files_of_a_stopped_instance_journal_entries;

/// Which instances have a unit or a journal,
/// and the survey that sorts them by whether their worktree is gone.
pub mod service_instances_with_units_and_their_survey;

/// The removal of a journal that takes only what was listed and judged.
pub mod service_journal_removal_of_what_was_judged;

/// The questions a pass asks about one journal folder.
pub mod service_state_cleaning_questions;

/// The pass that removes what is left of worktrees that are gone.
pub mod service_state_cleaning_pass;

/// Where the walk of the passes over the folders stands.
pub mod service_state_cleaning_place;

/// The task of a serving service that runs the passes.
pub mod service_state_cleaning_task;

/// The commit services of worktrees that no longer exist:
/// which worktree a service belongs to,
/// whether it is gone,
/// and the ending of its service through the record it left.
pub mod service_units_of_removed_worktrees;

/// The daily pass of the service's upkeep that runs the sweep under one account-wide hold.
pub mod service_stop_units_pass;
