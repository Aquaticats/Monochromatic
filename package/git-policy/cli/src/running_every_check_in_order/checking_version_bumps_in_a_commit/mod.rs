//! What:
//! What the `mono/dependent-version-bump` check answers with.
//! The check itself, its commit path, the planner’s view of a candidate and its decision
//! stand in `dependent_version/` until the round that moves them joins them here.
//! Why:
//! The version-bump check is one of the checks a commit runs,
//! so its answers stand in the folder that runs the checks.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `policy_dependent_version_outcomes.rs`:
//!   what the `mono/dependent-version-bump` check answers with:
//!   its outcomes,
//!   findings and corrections.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // checking_version_bumps_in_a_commit/index.ts: one `export * from './file'` per module below.
//! ```

/// What the `mono/dependent-version-bump` check answers with:
/// its outcomes,
/// findings and corrections.
pub mod policy_dependent_version_outcomes;
