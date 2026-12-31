//! What:
//!  The Rust port compared against the committed split printed manifest names corpus.
//! Why:
//!  The corpus was captured from the live TypeScript implementation before the Rust port,
//!  and every named round eight test and captured rejection case runs here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-eight.unit.test.ts
//! ```

use monochromatic_empty_home as _;

#[path = "split_printed_manifest_names_support/mod.rs"]
mod support;
