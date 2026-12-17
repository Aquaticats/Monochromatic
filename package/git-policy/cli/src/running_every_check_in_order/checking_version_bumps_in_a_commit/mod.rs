//! What:
//!  What the `mono/dependent-version-bump` check answers with,
//!  and the differential fixtures of the check's own policy types.
//!  The check itself,
//!  its commit path,
//!  the planner's view of a candidate and its decision
//!  stand in `dependent_version/` until the round that moves them joins them here.
//! Why:
//!  The version-bump check is one of the checks a commit runs,
//!  so its answers and its fixtures stand in the folder that runs the checks:
//!  a fixture that reads the check's policy types names a file of the program,
//!  and a library's file may name none.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `dependent_version_lifecycle.rs`:
//!   the dependent-version planner's view of a prepared candidate state.
//! - `dependent_version_policy.rs`:
//!   the decision and findings of `mono/dependent-version-bump`.
//! - `policy_dependent_version_commit.rs`:
//!   the commit path's notes,
//!   real-index listing and corrections.
//! - `policy_dependent_version_outcomes.rs`:
//!   what the `mono/dependent-version-bump` check answers with:
//!   its outcomes,
//!   findings and corrections.
//! - `policy_dependent_version.rs`:
//!   the `mono/dependent-version-bump` check over a lifecycle's candidate state.
//! - `policy_changed_package_version.rs`:
//!   the `mono/changed-package-version-bump` check over a lifecycle's candidate state.
//!
//! Its differential fixtures are test-only modules,
//! so a top doc lists none of them:
//! `dependent_version_fixture_json.rs`,
//! `dependent_version_fixture_output.rs` and `dependent_version_fixture_cases.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checking_version_bumps_in_a_commit/index.ts: one `export * from './file'` per module below.
//! ```

/// What the `mono/dependent-version-bump` check answers with:
/// its outcomes,
/// findings and corrections.
pub mod policy_dependent_version_outcomes;

/// The differential fixture reader and the canonical JSON writers;
/// never in the release build.
#[cfg(test)]
pub(crate) mod dependent_version_fixture_json;

/// The canonical renderings of the native planner's results;
/// never in the release build.
#[cfg(test)]
pub(crate) mod dependent_version_fixture_output;

/// One differential case evaluated by the native planner;
/// never in the release build.
#[cfg(test)]
pub(crate) mod dependent_version_fixture_cases;

/// The decision and findings of `mono/dependent-version-bump`.
pub mod dependent_version_policy;

/// The dependent-version planner's view of a prepared candidate state.
pub mod dependent_version_lifecycle;

/// The commit path's notes,
///  real-index listing and corrections.
pub mod policy_dependent_version_commit;

/// The `mono/dependent-version-bump` check over a lifecycle's candidate state.
pub mod policy_dependent_version;

/// The `mono/changed-package-version-bump` check over a lifecycle's candidate state.
pub(crate) mod policy_changed_package_version;

/// The native planner against the incumbent's recorded results;
/// never in the release build.
#[cfg(test)]
mod dependent_version_differential_tests;
