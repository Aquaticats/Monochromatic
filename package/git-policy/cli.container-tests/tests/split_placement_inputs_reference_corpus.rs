//! What:
//!  The Rust port comparison tests against the committed split placement input reference corpus.
//! Why:
//!  The corpus was captured from the live TypeScript modules before Rust was written,
//!  and each test materializes its own disposable fixture tree.
//!  See `fixtures/split-placement-inputs/README.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-*.ts
//! ```

use monochromatic_empty_home as _;

mod split_placement_inputs_corpus_support;
