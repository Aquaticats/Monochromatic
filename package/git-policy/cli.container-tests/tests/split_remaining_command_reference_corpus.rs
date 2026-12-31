//! What:
//!  The Rust port compared against the committed split remaining-command corpus.
//! Why:
//!  The corpus was captured from the live TypeScript implementation before the Rust port,
//!  and every named TypeScript case and captured rejection path runs here.
//!  See `fixtures/split-remaining-command/README.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-predicates.ts
//! ```

use monochromatic_empty_home as _;

#[path = "split_remaining_command_support/mod.rs"]
mod support;
