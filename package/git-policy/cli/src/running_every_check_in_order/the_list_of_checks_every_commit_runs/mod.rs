//! What:
//! One complete policy pass,
//! the direct fix,
//! and the list of shipped checks the pass runs.
//! Why:
//! What one pass runs,
//! in what order,
//! and how its fixes are settled is one decision,
//! so the three files that make it stand together.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_list_of_shipped_checks_argument_checks.rs`:
//!   the require-root and add-explicit checks over rule cores and repository facts.
//! - `the_list_of_shipped_checks.rs`:
//!   the shipped policies as checks over rule cores and repository facts.
//! - `one_complete_policy_pass.rs`:
//!   one complete pass:
//!   built-in policies,
//!   fixed transforms,
//!   optional policies.
//! - `fixing_files_in_place_command.rs`:
//!   the direct fix:
//!   converge corrections in memory,
//!   then install them.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // the_list_of_checks_every_commit_runs/index.ts: one `export * from './file'` per module below.
//! ```

/// The require-root and add-explicit checks over rule cores and repository facts.
pub mod the_list_of_shipped_checks_argument_checks;

/// The shipped policies as checks over rule cores and repository facts.
pub mod the_list_of_shipped_checks;

/// One complete pass:
///  built-in policies,
///  fixed transforms,
///  optional policies.
pub mod one_complete_policy_pass;

/// The direct fix:
///  converge corrections in memory,
///  then install them.
pub mod fixing_files_in_place_command;
