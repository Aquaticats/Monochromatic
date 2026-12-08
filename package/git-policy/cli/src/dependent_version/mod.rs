//! What:
//!  The program's half of the dependent-version policy:
//!  the planner's view of a prepared candidate state,
//!  the decision the policy takes over it,
//!  and the commit path's corrections.
//! Why:
//!  These four read the program's own types,
//!  so they stand in the program while the planner itself is the library
//!  `monochromatic-dependent-version-bump-check`.
//!  A library's file may name no file of the program
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Policy-bound version files stay out").
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `dependent_version_policy.rs`:
//!   the decision and findings of `mono/dependent-version-bump`.
//! - `dependent_version_lifecycle.rs`:
//!   the dependent-version planner's view of a prepared candidate state.
//! - `policy_dependent_version_commit.rs`:
//!   the commit path's notes,
//!   real-index listing and corrections.
//! - `policy_dependent_version.rs`:
//!   the `mono/dependent-version-bump` check over a lifecycle's candidate state.
//!
//! The planner,
//! the manifest and import facts,
//! the plan and the YAML reading stand in the library's own package now,
//! `package/dependent-version-bump-check/core-rust`.
//! `dependent_version_differential_tests.rs` is a test-only module and a top doc lists none of those.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dependent_version/index.ts: one `export * from './file'` per module below.
//! ```

/// The decision and findings of `mono/dependent-version-bump`.
pub mod dependent_version_policy;

/// The dependent-version planner's view of a prepared candidate state.
pub mod dependent_version_lifecycle;

/// The commit path's notes,
///  real-index listing and corrections.
pub mod policy_dependent_version_commit;

/// The `mono/dependent-version-bump` check over a lifecycle's candidate state.
pub mod policy_dependent_version;

/// The native planner against the incumbent's recorded results;
/// never in the release build.
#[cfg(test)]
mod dependent_version_differential_tests;
