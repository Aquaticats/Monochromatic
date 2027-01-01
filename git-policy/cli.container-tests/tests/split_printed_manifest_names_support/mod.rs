//! What:
//!  Shared fixture and runner modules for the split printed manifest names reference corpus.
//! Why:
//!  The integration target declares one support module while the cases split by reading group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-eight.unit.test.ts
//! ```

/// The fixture materializer and value normalizer.
pub mod split_printed_manifest_names_fixture_tree;

/// The reference case runner.
pub mod split_printed_manifest_names_runner;

/// The round eight named and extra cases.
pub mod split_printed_manifest_names_round_eight_cases;

/// The published-name and lifted-library cases.
pub mod split_printed_manifest_names_published_cases;

/// The code-region and byte-test declaration cases.
pub mod split_printed_manifest_names_declaration_cases;

/// The fixture index checks.
pub mod split_printed_manifest_names_index_cases;
