//! What:
//!  The Rust port comparison tests against the committed split lifted path claims reference corpus.
//! Why:
//!  The corpus was captured from the live TypeScript modules before Rust was written,
//!  and every captured case materializes its own disposable fixture tree.
//!  See `fixtures/split-lifted-path-claims/README.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-the-path-a-lifted-file-stands-at.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-the-paths-a-lift-owes.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-library-has-left.ts
//! ```

use monochromatic_empty_home as _;

#[path = "split_lifted_path_claims_support/mod.rs"]
mod support;
