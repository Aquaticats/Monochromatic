//! What:
//!  Shared fixture materializer,
//!  normalization and case runner for the split library source rounds corpus.
//! Why:
//!  Every case materializes its committed tree in a disposable folder,
//!  strips `.fixture` sample names and compares the normalized outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod split_library_source_rounds_support;
//! ```

/// The committed fixture tree materializer.
pub mod split_library_source_rounds_fixture_tree;

/// Outcome normalization and envelopes.
pub mod split_library_source_rounds_normalization;

/// The one-case runner.
pub mod split_library_source_rounds_runner;

/// Fixture index integrity checks.
pub mod split_library_source_rounds_index_cases;

/// Round six captured cases.
pub mod split_library_source_rounds_round_six_cases;

/// Round one captured cases.
pub mod split_library_source_rounds_round_one_cases;

/// Round twelve captured cases.
pub mod split_library_source_rounds_round_twelve_cases;

/// Lifted library source captured cases.
pub mod split_library_source_rounds_lifted_sources_cases;
