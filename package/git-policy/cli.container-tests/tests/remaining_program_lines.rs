//! What:
//!  The round eleven and round thirteen readings of the program's manifest
//!  over the captured split program dependency cases.
//! Why:
//!  The TypeScript test reads both rounds on one fixture tree and asserts round eleven beside round thirteen,
//!  so this target calls both Rust readers on each listed case and compares both captured readings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
//! ```

use monochromatic_empty_home as _;

#[path = "remaining_program_lines_support/mod.rs"]
mod support;
