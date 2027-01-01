//! What:
//!  The manifest dependency grammar checked against the captured TypeScript corpus.
//! Why:
//!  Every direct vector,
//!  every captured TypeScript manifest case and every disposable materialization
//!  is compared through the public Rust records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run the captured manifest cases against the Rust port
//! ```

use monochromatic_empty_home as _;

#[path = "split_manifest_syntax_support/mod.rs"]
mod support;

#[path = "split_manifest_syntax_support/split_manifest_syntax_name_and_table.rs"]
mod name_and_table;

#[path = "split_manifest_syntax_support/split_manifest_syntax_line_and_entry.rs"]
mod line_and_entry;

#[path = "split_manifest_syntax_support/split_manifest_syntax_path_and_manifest.rs"]
mod path_and_manifest;

#[path = "split_manifest_syntax_support/split_manifest_syntax_round_five.rs"]
mod round_five;

#[path = "split_manifest_syntax_support/split_manifest_syntax_round_thirteen.rs"]
mod round_thirteen;

#[path = "split_manifest_syntax_support/split_manifest_syntax_other_typescript.rs"]
mod other_typescript;
