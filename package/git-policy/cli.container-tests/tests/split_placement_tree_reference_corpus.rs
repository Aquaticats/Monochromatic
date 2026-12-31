//! What:
//!  The Rust port comparison tests against the committed split placement tree reference corpus.
//! Why:
//!  The corpus was captured from the live TypeScript placement data and tree fact modules before Rust was written,
//!  and each test materializes its own disposable fixture tree.
//!  See `fixtures/split-placement-tree/README.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placement-data.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placements-the-trees-facts.ts
//! ```

use monochromatic_empty_home as _;

mod split_placement_tree_support;
