//! What:
//!  The Rust port compared against the committed split library source rounds corpus.
//! Why:
//!  The corpus was captured from the live TypeScript implementation before the Rust port,
//!  and every named round test and captured rejection path runs here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-six-over-the-lifted-packages.unit.test.ts
//! ```

use monochromatic_empty_home as _;

/// Shared fixture,
/// normalization,
/// runner and case modules.
#[path = "split_library_source_rounds_support/mod.rs"]
mod support;
