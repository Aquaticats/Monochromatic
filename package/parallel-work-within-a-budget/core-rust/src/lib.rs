//! What:
//!  The crate root of the job budget library:
//!  it declares the one folder every file of this crate stands in.
//! Why:
//!  A crate needs one root,
//!  and the placement data gives this library exactly one target folder,
//!  so the root names that folder and nothing else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // src/index.ts
//! export * from './running_independent_jobs_side_by_side/index';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Runs independent jobs side by side,
/// no more than a set number at once,
/// and keeps one job's failure from ending the others.
pub mod running_independent_jobs_side_by_side;
