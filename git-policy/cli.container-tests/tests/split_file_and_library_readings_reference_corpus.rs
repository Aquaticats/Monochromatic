//! What:
//!  The Rust port compared against the committed split file and library readings corpus.
//! Why:
//!  The corpus was captured from the live TypeScript implementation before the Rust port,
//!  and every named case and rejected input runs here.
//!  See `fixtures/split-file-and-library-readings/README.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-file-readings.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-library-and-folder-readings.ts
//! ```

use monochromatic_empty_home as _;

#[path = "split_file_and_library_readings_support/mod.rs"]
mod support;
