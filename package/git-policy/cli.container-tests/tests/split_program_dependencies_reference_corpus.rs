//! What:
//!  The Rust port compared against the committed split program dependencies corpus.
//! Why:
//!  The corpus was captured from the live TypeScript implementation before the Rust port,
//!  and every named round thirteen test,
//!  shape,
//!  refusal and direct vector runs here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
//! ```

use monochromatic_empty_home as _;

#[path = "split_program_dependencies_support/mod.rs"]
mod support;
