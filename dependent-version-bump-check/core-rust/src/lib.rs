//! What:
//!  The crate root of the dependent-version bump planner:
//!  it declares the one folder every file of this crate stands in.
//! Why:
//!  A crate needs one root,
//!  and the placement data gives this library exactly one target folder,
//!  so the root names that folder and nothing else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // src/index.ts
//! export * from './planning_version_bumps_of_dependents/index';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Plans a version bump for every package that depends on a package whose version was raised.
pub mod planning_version_bumps_of_dependents;
