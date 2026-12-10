//! What:
//! Runs every check one after another for a commit or a push:
//! the engine and the built-in policies,
//! the list of checks every commit runs,
//! and the version-bump check a later round brings here.
//! Why:
//! A commit or a push is judged by checks that run in one order,
//! so the folders that decide what runs, and what each one decides,
//! stand together.
//!
//! Child folders,
//! each using only child folders listed before it:
//!
//! - `running_policies_and_settling_their_corrections/`
//! - `checking_version_bumps_in_a_commit/`
//! - `the_built_in_policies/`
//! - `the_list_of_checks_every_commit_runs/`
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // running_every_check_in_order/index.ts: one `export * from './child'` per child folder below.
//! ```

pub mod checking_version_bumps_in_a_commit;
pub mod fixing_markdown_in_process;
pub mod putting_the_corrected_files_of_a_fix_into_the_worktree;
pub mod running_policies_and_settling_their_corrections;
pub mod running_the_policies_at_one_point_and_deciding_the_outcome;
pub mod the_built_in_policies;
pub mod the_list_of_checks_every_commit_runs;
pub mod the_repository_facts_the_transforms_and_the_events_of_a_check;
