//! What:
//!  The Rust port compared against the committed split round five corpus.
//! Why:
//!  The corpus was captured from the live TypeScript implementation before the Rust port,
//!  and every named round five test and captured rejection path runs here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-five.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-the-reading.ts
//! ```

use monochromatic_empty_home as _;

/// Shared fixture,
/// normalization,
/// runner and case modules.
#[path = "split_round_five_support/mod.rs"]
mod support;
