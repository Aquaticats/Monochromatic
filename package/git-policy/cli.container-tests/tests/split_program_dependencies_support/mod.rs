//! What:
//!  Shared fixture materializer,
//!  normalization and runner modules for the split program dependencies corpus.
//! Why:
//!  One integration test target declares the support modules while the cases
//!  split by reading group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
//! ```

/// The disposable fixture tree materializer.
pub mod split_program_dependencies_fixture_tree;

/// The root and error detail normalization helpers.
pub mod split_program_dependencies_normalization;

/// The captured case runner and outcome builders.
pub mod split_program_dependencies_runner;

/// The round thirteen line behavior cases.
pub mod split_program_dependencies_round_thirteen_cases;

/// The round thirteen dependency shape cases.
pub mod split_program_dependencies_round_thirteen_shape_cases;

/// The list,
/// refusal and direct tree cases.
pub mod split_program_dependencies_round_thirteen_list_and_extra_cases;

/// Direct vectors for the public helper functions.
pub mod split_program_dependencies_pure_cases;
