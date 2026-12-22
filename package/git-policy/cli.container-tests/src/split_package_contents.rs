//! What:
//!  The public surface of the split package contents readers.
//! Why:
//!  Later modules bind to one import path for the program packages,
//!  lifted package facts,
//!  package source count and fall-short sentences,
//!  instead of reaching into each sibling file.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-what-a-lifted-package-holds.ts`
//!  and
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-what-the-program-may-take.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './the-crate-split-rounds-left-what-a-lifted-package-holds.ts';
//! export * from './the-crate-split-rounds-left-what-the-program-may-take.ts';
//! ```

/// Re-export the lifted package fact reader and its types.
pub use crate::split_package_contents_package_facts::{
    BUILD_FILE,
    LiftedPackageHolds,
    PackageFacts,
    README_FILE,
    what_a_lifted_package_holds,
};
/// Re-export the package source counter.
pub use crate::split_package_contents_package_source_count::package_source_count_of;
/// Re-export the forbidden program package reader and its answer.
pub use crate::split_package_contents_program_packages::{
    ProgramPackages,
    program_packages_in,
};
/// Re-export the lifted package fall-short sentences.
pub use crate::split_package_contents_why_package_falls_short::why_the_package_falls_short;
/// Re-export the typed read refusal returned by the package source counter.
pub use crate::split_placement_inputs_error::SplitPlacementInputsError;
